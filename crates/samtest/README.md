# samtest

Public Samtest crate. Re-exports macros and assertion DSL.

```rust
use samtest::prelude::*;

describe!("math", {
    it!("adds numbers", {
        expect!(2 + 2).to_equal(4);
    });
});
```
