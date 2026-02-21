# Samtest

Vitest-inspired testing for Rust.

## Install (workspace dev)

```
cargo install --path crates/samtest-cli
```

## Build

```
cargo build
```

## Usage

```
samtest run
samtest run math::
samtest watch --clear
samtest watch --smart
```

Smart watch runs `cargo test -p <package>` when a change maps to a specific
package, otherwise it falls back to a full run.

## Test DSL

```rust
use samtest::prelude::*;

describe!("math", {
    it!("adds numbers", {
        expect!(2 + 2).to_equal(4);
    });

    it!("subtracts numbers", {
        expect!(5 - 3).to_equal(2);
    });
});
```

## Single Crate Import

Most users only need the `samtest` crate:

```toml
[dev-dependencies]
samtest = "<version>"
```

This re-exports the macros and expectation DSL in `samtest::prelude`.

```rust
use samtest::prelude::*;

describe!("smoke", {
    it!("works", {
        expect!(1 + 1).to_equal(2);
    });
});
```

## Expect Tests (Snapshots)

Use `expect_snapshot!` for value snapshots and `expect_output!` for captured stdout.

```rust
use samtest::prelude::*;

it!("snapshots", {
    expect_snapshot!(2 + 2, "4");
    expect_output!({
        println!("hello");
    }, "hello\n");
});
```

Update snapshots:

```
SAMTEST_UPDATE=1 samtest run
```

## *.test.rs files

Samtest recognizes `tests/**/*.test.rs` and generates a harness at
`tests/samtest_generated.rs` before running tests.
