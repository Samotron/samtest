# AGENTS.md

This repo is a Rust workspace for Samtest (core library, macros, CLI, and examples).
Use these notes to work quickly and follow existing conventions.

## Repository map
- Workspace root: `Cargo.toml`
- Crates: `crates/samtest-core`, `crates/samtest-macros`, `crates/samtest`, `crates/samtest-cli`
- Tests: `tests/**/*.test.rs` (auto-harness) and crate-local `tests/*.rs`
- CLI binary: `crates/samtest-cli/src/main.rs` (bin name: `samtest`)
- Examples: `examples/example-project`, `examples/test-files`

## Build / lint / test commands

### Build
- Workspace build: `cargo build`
- Build a specific crate: `cargo build -p samtest-core`
- Build the CLI only: `cargo build -p samtest-cli`

### Test
- Workspace tests: `cargo test`
- Single crate tests: `cargo test -p samtest-core`
- Single test by name (cargo): `cargo test test_name_substring`
- Single test by name in a crate: `cargo test -p samtest-cli run_with_pattern_runs`

### Samtest CLI (preferred for Samtest DSL)
- Run all: `samtest run`
- Run tests matching pattern: `samtest run math::` or `samtest run to_equal_passes`
- Watch mode: `samtest watch --clear` or `samtest watch --smart`
- Update snapshots: `SAMTEST_UPDATE=1 samtest run`

### Lint / format
- There is no repo-local `rustfmt.toml` or `clippy.toml`.
- Formatting (if needed): `cargo fmt` (default rustfmt rules).
- Linting (if needed): `cargo clippy --all-targets --all-features`.

### CI parity
- CI uses `cargo build` and `cargo test` (see `.github/workflows/ci.yml`).

## Code style guidelines

### General Rust style
- Edition: 2024 for all crates.
- Prefer small, focused modules; keep public re-exports in `lib.rs`.
- Avoid unnecessary comments; add only when behavior is non-obvious.
- Keep functions single-purpose; favor helpers for parsing/formatting.
- Use `Result<T, E>` and `Option<T>` for fallible/optional logic instead of panics,
  except when intentionally failing tests or enforcing invariants.

### Imports
- Standard library first, then external crates, then internal modules.
- Group imports by source and keep them minimal.
- Prefer explicit imports for commonly used items (e.g., `use std::fs;`).

### Formatting
- Use rustfmt defaults.
- Keep line lengths reasonable; split long format strings or chained calls.
- Keep `match` arms tight and return early when possible.

### Naming
- Types/structs/enums: `CamelCase`.
- Functions/variables/modules: `snake_case`.
- Constants: `SCREAMING_SNAKE_CASE`.
- Test names: descriptive strings for `describe!`/`it!`, and
  `snake_case` for normal `#[test]` fns.

### Error handling
- CLI uses `anyhow::Result` for top-level error propagation.
- Prefer `?` to bubble errors instead of `unwrap` in non-test code.
- Use `expect` only when the failure is unrecoverable and message is actionable.
- When emitting user-facing errors, include enough context to diagnose issues.

### Panics and test behavior
- Panics are expected in assertion helpers and snapshot mismatch logic.
- `samtest_core::install_panic_hook` is used by the CLI to render clean output.

### Strings and snapshots
- Use `expect_snapshot!` and `expect_output!` for snapshot testing.
- Snapshots are inline literals; updating uses `SAMTEST_UPDATE=1`.
- Snapshot updates rewrite literals in source files; avoid manual edits while updating.

### Tests and harness
- Samtest auto-discovers `tests/**/*.test.rs` and generates
  `tests/samtest_generated.rs` before running.
- Do not manually edit `tests/samtest_generated.rs` (it is generated).

### CLI behavior
- `samtest run` shells out to `cargo test` with JSON output.
- `samtest watch --smart` maps file changes to a package via cargo metadata.

## Repository-specific conventions

### Macros
- Procedural macros live in `crates/samtest-macros`.
- Macro expansion logic favors simple parsing with `syn` and string sanitization.
- Use `describe!` for suites and `it!` for tests; test names become `doc` strings.

### Output formatting
- Test output is formatted in `crates/samtest-core/src/output.rs`.
- Failure parsing recognizes lines starting with `Expected:`/`Received:`.

### Integration tests
- CLI integration tests run the `samtest` binary via `CARGO_BIN_EXE_samtest`.
- Some tests set `SAMTEST_UPDATE` to avoid snapshot failures.

## Workspace hygiene
- Avoid editing generated files under `target/`.
- Keep examples in `examples/` working with `cargo test` and `samtest run`.

## External agent rules
- No Cursor rules found (`.cursor/rules/` or `.cursorrules`).
- No Copilot rules found (`.github/copilot-instructions.md`).

## Useful references
- `README.md` for user-facing usage and DSL examples.
- `.github/workflows/ci.yml` for CI commands.
- `scripts/README.md` for release workflow notes.
