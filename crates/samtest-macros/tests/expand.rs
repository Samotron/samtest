use samtest::prelude::*;

describe!("math", {
    it!("adds numbers", {
        expect!(2 + 2).to_equal(4);
    });

    describe!("nested", {
        it!("subtracts numbers", {
            expect!(5 - 3).to_equal(2);
        });
    });
});
