use serde::Deserialize;
use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestStatus {
    Passed,
    Failed,
    Ignored,
}

#[derive(Debug)]
pub struct TestReport {
    pub status: TestStatus,
    pub name: String,
    pub display_name: String,
    pub suite: String,
    pub stdout: String,
    pub failure: Option<FailureMessage>,
}

#[derive(Debug)]
pub struct FailureMessage {
    pub expected: String,
    pub received: String,
    pub raw: String,
}

pub struct TestCollector {
    tests: Vec<TestReport>,
    fail_count: usize,
    pass_count: usize,
    ignore_count: usize,
}

impl TestCollector {
    pub fn new() -> Self {
        Self {
            tests: Vec::new(),
            fail_count: 0,
            pass_count: 0,
            ignore_count: 0,
        }
    }

    pub fn ingest_line(&mut self, line: &str) {
        let Ok(msg) = serde_json::from_str::<CargoMessage>(line) else {
            return;
        };

        if let Some(event) = msg.test_event() {
            if event.event == "started" {
                return;
            }
            let status = match event.event.as_str() {
                "ok" => TestStatus::Passed,
                "failed" => TestStatus::Failed,
                "ignored" => TestStatus::Ignored,
                _ => return,
            };
            let name = event.name.unwrap_or_else(|| "unknown".to_string());
            let stdout = event.stdout.unwrap_or_default();
            let (suite, display_name) = split_display_name(&name);
            let failure = parse_failure(&stdout);
            self.tests.push(TestReport {
                status,
                name,
                display_name,
                suite,
                stdout,
                failure,
            });
            match status {
                TestStatus::Passed => self.pass_count += 1,
                TestStatus::Failed => self.fail_count += 1,
                TestStatus::Ignored => self.ignore_count += 1,
            }
        }
    }

    pub fn render(&self, duration: Duration) -> String {
        let mut lines = Vec::new();
        let grouped = group_by_suite(&self.tests);
        let (suite_failed, suite_passed) = suite_summary(&grouped);
        for (suite, tests) in grouped {
            lines.push(format!("{}", suite));
            for test in tests {
                let prefix = match test.status {
                    TestStatus::Passed => "PASS",
                    TestStatus::Failed => "FAIL",
                    TestStatus::Ignored => "SKIP",
                };
                lines.push(format!(" {}  {}", prefix, test.display_name));
                if test.status == TestStatus::Failed {
                    if let Some(failure) = &test.failure {
                        lines.push(format!("   Expected: {}", failure.expected));
                        lines.push(format!("   Received: {}", failure.received));
                    } else if !test.stdout.trim().is_empty() {
                        for line in test.stdout.lines() {
                            lines.push(format!("   {}", line));
                        }
                    }
                }
            }
            lines.push(String::new());
        }
        lines.push(format!(
            "Test Suites: {} failed, {} passed",
            suite_failed, suite_passed
        ));
        lines.push(format!(
            "Tests:       {} failed, {} passed, {} skipped",
            self.fail_count, self.pass_count, self.ignore_count
        ));
        lines.push(format!("Time:        {:.2}s", duration.as_secs_f32()));
        lines.join("\n")
    }
}

fn group_by_suite(tests: &[TestReport]) -> BTreeMap<String, Vec<&TestReport>> {
    let mut map = BTreeMap::new();
    for test in tests {
        map.entry(test.suite.clone())
            .or_insert_with(Vec::new)
            .push(test);
    }
    map
}

#[derive(Deserialize)]
struct CargoMessage {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    event: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    stdout: Option<String>,
}

#[derive(Deserialize)]
struct TestEvent {
    event: String,
    name: Option<String>,
    stdout: Option<String>,
}

impl CargoMessage {
    fn test_event(self) -> Option<TestEvent> {
        if self.kind != "test" {
            return None;
        }
        Some(TestEvent {
            event: self.event.unwrap_or_default(),
            name: self.name,
            stdout: self.stdout,
        })
    }
}

fn split_display_name(raw: &str) -> (String, String) {
    let short = raw.rsplit("::").next().unwrap_or(raw);
    let trimmed = strip_unique_suffix(short);
    if let Some((suite, rest)) = trimmed.split_once("__") {
        (
            suite.to_string(),
            format!("{}::{}", suite, rest.replace('_', " ")),
        )
    } else {
        ("tests".to_string(), trimmed.to_string())
    }
}

fn strip_unique_suffix(name: &str) -> &str {
    let mut parts = name.rsplitn(2, "__");
    let maybe_id = parts.next().unwrap_or(name);
    let base = parts.next();
    if maybe_id.chars().all(|c| c.is_ascii_digit()) {
        return base.unwrap_or(name);
    }
    name
}

fn parse_failure(stdout: &str) -> Option<FailureMessage> {
    let mut expected = None;
    let mut received = None;
    let mut raw = Vec::new();
    for line in stdout.lines() {
        raw.push(line.to_string());
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Expected:") {
            expected = Some(rest.trim().to_string());
        }
        if let Some(rest) = trimmed.strip_prefix("Received:") {
            received = Some(rest.trim().to_string());
        }
    }
    match (expected, received) {
        (Some(expected), Some(received)) => Some(FailureMessage {
            expected,
            received,
            raw: raw.join("\n"),
        }),
        _ => None,
    }
}

fn suite_summary(grouped: &BTreeMap<String, Vec<&TestReport>>) -> (usize, usize) {
    let mut failed = 0;
    let mut passed = 0;
    for tests in grouped.values() {
        if tests.iter().any(|test| test.status == TestStatus::Failed) {
            failed += 1;
        } else {
            passed += 1;
        }
    }
    (failed, passed)
}
