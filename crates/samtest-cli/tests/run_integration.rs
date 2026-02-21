use std::process::{Command, Stdio};

fn set_update_env() {
    unsafe {
        std::env::set_var("SAMTEST_UPDATE", "1");
    }
}

#[test]
fn run_outputs_expected_received() {
    set_update_env();
    let child = Command::new(env!("CARGO_BIN_EXE_samtest"))
        .arg("run")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn samtest");

    let output = child.wait_with_output().expect("run samtest");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Test Suites:"));
}

#[test]
fn run_with_pattern_runs() {
    set_update_env();
    let output = Command::new(env!("CARGO_BIN_EXE_samtest"))
        .args(["run", "to_equal_passes"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run samtest");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Tests:"));
}
