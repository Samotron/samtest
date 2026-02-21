use samtest_core::TestCollector;
use std::time::Duration;

#[test]
fn renders_expected_received() {
    let mut collector = TestCollector::new();
    let line = r#"{"type":"test","event":"failed","name":"math__adds__1","stdout":"Expected: 2\nReceived: 3"}"#;
    collector.ingest_line(line);
    let output = collector.render(Duration::from_millis(10));
    assert!(output.contains("Expected: 2"));
    assert!(output.contains("Received: 3"));
}
