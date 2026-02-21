use samtest_core::expect;
use std::fmt::Write;

#[test]
fn expect_macro_works() {
    expect!(1 + 1).to_equal(2);
}

#[test]
fn expect_snapshot_macro_matches() {
    samtest_core::expect_snapshot!("hello", "hello");
}

#[test]
fn expect_output_macro_matches() {
    samtest_core::expect_output!(
        out,
        {
            let _ = writeln!(out, "hello");
        },
        "hello\n"
    );
}
