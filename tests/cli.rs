use std::path::Path;
use std::process::Command;

const BINARY: &str = env!("CARGO_BIN_EXE_log-summary");

#[test]
fn summarises_the_example_and_honours_top() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/app.jsonl");
    let output = Command::new(BINARY)
        .arg(sample)
        .args(["--top", "1"])
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Valid entries: 4\nError entries: 3\nInvalid lines: 1\nTop services by errors:\n       2  \"worker\"\n"
    );
}

#[test]
fn reports_an_unreadable_input() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/missing.jsonl");
    let output = Command::new(BINARY).arg(missing).output().unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing.jsonl"));
}
