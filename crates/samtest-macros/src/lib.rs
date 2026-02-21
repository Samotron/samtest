use proc_macro::TokenStream;
use quote::{format_ident, quote};
use std::sync::atomic::{AtomicUsize, Ordering};
use syn::{parse::Parse, parse_macro_input, Block, LitStr, Token};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct DescribeInput {
    name: LitStr,
    block: Block,
}

impl Parse for DescribeInput {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let name: LitStr = input.parse()?;
        input.parse::<Token![,]>()?;
        let block: Block = input.parse()?;
        Ok(Self { name, block })
    }
}

struct ItInput {
    name: LitStr,
    block: Block,
}

impl Parse for ItInput {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let name: LitStr = input.parse()?;
        input.parse::<Token![,]>()?;
        let block: Block = input.parse()?;
        Ok(Self { name, block })
    }
}

#[proc_macro]
pub fn describe(input: TokenStream) -> TokenStream {
    let DescribeInput { name, block } = parse_macro_input!(input as DescribeInput);
    let mut ctx = Context::new(vec![name.value()]);
    let items = expand_block(&block, &mut ctx);
    TokenStream::from(quote! { #(#items)* })
}

#[proc_macro]
pub fn it(input: TokenStream) -> TokenStream {
    let ItInput { name, block } = parse_macro_input!(input as ItInput);
    let mut ctx = Context::new(Vec::new());
    let item = expand_it(&name.value(), &block, &mut ctx);
    TokenStream::from(quote! { #item })
}

struct Context {
    path: Vec<String>,
}

impl Context {
    fn new(path: Vec<String>) -> Self {
        Self { path }
    }

    fn push(&mut self, name: String) {
        self.path.push(name);
    }

    fn pop(&mut self) {
        self.path.pop();
    }
}

fn expand_block(block: &Block, ctx: &mut Context) -> Vec<proc_macro2::TokenStream> {
    let mut items = Vec::new();
    for stmt in &block.stmts {
        if let Some(expanded) = try_expand_describe(stmt, ctx) {
            items.extend(expanded);
            continue;
        }
        if let Some(expanded) = try_expand_it(stmt, ctx) {
            items.push(expanded);
            continue;
        }
        items.push(quote! { #stmt });
    }
    items
}

fn try_expand_describe(
    stmt: &syn::Stmt,
    ctx: &mut Context,
) -> Option<Vec<proc_macro2::TokenStream>> {
    let expr = match stmt {
        syn::Stmt::Expr(expr, _) => expr,
        _ => return None,
    };
    let call = match expr {
        syn::Expr::Macro(mac) => &mac.mac,
        _ => return None,
    };
    if !call.path.is_ident("describe") {
        return None;
    }
    let DescribeInput { name, block } = syn::parse2(call.tokens.clone()).ok()?;
    ctx.push(name.value());
    let items = expand_block(&block, ctx);
    ctx.pop();
    Some(items)
}

fn try_expand_it(stmt: &syn::Stmt, ctx: &mut Context) -> Option<proc_macro2::TokenStream> {
    let expr = match stmt {
        syn::Stmt::Expr(expr, _) => expr,
        _ => return None,
    };
    let call = match expr {
        syn::Expr::Macro(mac) => &mac.mac,
        _ => return None,
    };
    if !call.path.is_ident("it") {
        return None;
    }
    let ItInput { name, block } = syn::parse2(call.tokens.clone()).ok()?;
    Some(expand_it(&name.value(), &block, ctx))
}

fn expand_it(it_name: &str, block: &Block, ctx: &mut Context) -> proc_macro2::TokenStream {
    let mut path = ctx.path.clone();
    path.push(it_name.to_string());
    let canonical_name = path
        .iter()
        .map(|part| sanitize(part))
        .collect::<Vec<_>>()
        .join("__");
    let unique = unique_name(&canonical_name);
    let ident = format_ident!("{}", unique);
    quote! {
        #[test]
        #[doc = #canonical_name]
        fn #ident() #block
    }
}

fn sanitize(input: &str) -> String {
    let mut out = String::new();
    let mut prev_us = false;
    for ch in input.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_us = false;
        } else if !prev_us {
            out.push('_');
            prev_us = true;
        }
    }
    if out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() {
        out.push_str("test");
    }
    out
}

fn unique_name(base: &str) -> String {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    format!("{}__{}", base, id)
}
