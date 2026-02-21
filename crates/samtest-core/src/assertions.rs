use regex::Regex;

pub struct Expect<T> {
    value: T,
}

pub fn expect<T>(value: T) -> Expect<T> {
    Expect { value }
}

fn panic_expected_received(expected: &str, received: &str) -> ! {
    panic!("Expected: {}\nReceived: {}", expected, received);
}

fn panic_expected_received_debug<T: std::fmt::Debug>(expected: T, received: T) -> ! {
    panic!("Expected: {:?}\nReceived: {:?}", expected, received);
}

#[macro_export]
macro_rules! expect {
    ($value:expr) => {
        $crate::expect($value)
    };
}

impl<T> Expect<T> {
    pub fn to_be(self, expected: T)
    where
        T: PartialEq + std::fmt::Debug,
    {
        if self.value != expected {
            panic_expected_received_debug(expected, self.value);
        }
    }

    pub fn to_equal(self, expected: T)
    where
        T: PartialEq + std::fmt::Debug,
    {
        if self.value != expected {
            panic_expected_received_debug(expected, self.value);
        }
    }

    pub fn to_be_true(self)
    where
        T: Into<bool>,
    {
        if !self.value.into() {
            panic_expected_received("true", "false");
        }
    }

    pub fn to_be_false(self)
    where
        T: Into<bool>,
    {
        if self.value.into() {
            panic_expected_received("false", "true");
        }
    }

    pub fn to_contain<U>(self, element: U)
    where
        T: IntoIterator<Item = U>,
        U: PartialEq + std::fmt::Debug,
    {
        let mut found = false;
        let mut count = 0;
        for item in self.value.into_iter() {
            count += 1;
            if item == element {
                found = true;
                break;
            }
        }
        if !found {
            panic!(
                "Expected: collection containing {:?}\nReceived: {} item(s)",
                element, count
            );
        }
    }

    pub fn to_match(self, pattern: &str)
    where
        T: AsRef<str>,
    {
        let re = Regex::new(pattern).expect("Invalid regex pattern");
        let value = self.value.as_ref();
        if !re.is_match(value) {
            panic!("Expected: /{}/\nReceived: {}", pattern, value);
        }
    }
}

impl<T> Expect<Option<T>>
where
    T: std::fmt::Debug,
{
    pub fn to_be_none(self) {
        if self.value.is_some() {
            panic!("Expected: None\nReceived: {:?}", self.value);
        }
    }

    pub fn to_be_some(self) {
        if self.value.is_none() {
            panic!("Expected: Some(..)\nReceived: None");
        }
    }
}

impl<F> Expect<F>
where
    F: FnOnce() + std::panic::UnwindSafe,
{
    pub fn to_panic(self) {
        let result = std::panic::catch_unwind(self.value);
        if result.is_ok() {
            panic!("Expected: panic\nReceived: no panic");
        }
    }
}
