use samtest::prelude::*;

describe!("test-files", {
    it!("detects .test.rs", {
        expect!(2 + 2).to_equal(4);
    });
});
