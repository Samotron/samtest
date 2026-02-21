use samtest_core::expect;

#[test]
fn to_equal_passes() {
    expect(2 + 2).to_equal(4);
}

#[test]
fn to_equal_fails_with_message() {
    let result = std::panic::catch_unwind(|| {
        expect(2 + 2).to_equal(5);
    });
    assert!(result.is_err());
    let msg = match result.err().unwrap().downcast::<String>() {
        Ok(msg) => *msg,
        Err(payload) => match payload.downcast::<&str>() {
            Ok(msg) => msg.to_string(),
            Err(_) => "".to_string(),
        },
    };
    assert!(msg.contains("Expected:"));
    assert!(msg.contains("Received:"));
}

#[test]
fn to_be_some_none() {
    expect(Some(1)).to_be_some();
    expect::<Option<i32>>(None).to_be_none();
}

#[test]
fn to_be_some_fails_message() {
    let result = std::panic::catch_unwind(|| {
        expect::<Option<i32>>(None).to_be_some();
    });
    assert!(result.is_err());
    let msg = match result.err().unwrap().downcast::<String>() {
        Ok(msg) => *msg,
        Err(payload) => match payload.downcast::<&str>() {
            Ok(msg) => msg.to_string(),
            Err(_) => "".to_string(),
        },
    };
    assert!(msg.contains("Expected:"));
    assert!(msg.contains("Received:"));
}

#[test]
fn to_match_passes() {
    expect("hello vitest").to_match("vitest");
}

#[test]
fn to_match_fails_message() {
    let result = std::panic::catch_unwind(|| {
        expect("hello vitest").to_match("nomatch");
    });
    assert!(result.is_err());
    let msg = match result.err().unwrap().downcast::<String>() {
        Ok(msg) => *msg,
        Err(payload) => match payload.downcast::<&str>() {
            Ok(msg) => msg.to_string(),
            Err(_) => "".to_string(),
        },
    };
    assert!(msg.contains("Expected:"));
    assert!(msg.contains("Received:"));
}

#[test]
fn to_panic_passes() {
    expect(|| panic!("boom")).to_panic();
}

#[test]
fn to_panic_fails_message() {
    let result = std::panic::catch_unwind(|| {
        expect(|| {}).to_panic();
    });
    assert!(result.is_err());
    let msg = match result.err().unwrap().downcast::<String>() {
        Ok(msg) => *msg,
        Err(payload) => match payload.downcast::<&str>() {
            Ok(msg) => msg.to_string(),
            Err(_) => "".to_string(),
        },
    };
    assert!(msg.contains("Expected:"));
    assert!(msg.contains("Received:"));
}
