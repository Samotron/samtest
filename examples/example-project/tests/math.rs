use samtest::prelude::*;

describe!("math", {
    it!("adds numbers", {
        expect!(2 + 2).to_equal(4);
    });

    it!("fails when wrong", {
        expect!(2 + 2).to_equal(5);
    });

    it!("matches text", {
        expect!("hello vitest").to_match("vitest");
    });
});
