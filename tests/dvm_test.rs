use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn run_dvm(source: &str) -> std::process::Output {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "damn_dvm_test_{}_{}.damn",
        std::process::id(),
        id
    ));

    fs::write(&path, source).expect("failed to write DVM test source");
    let output = Command::new(env!("CARGO_BIN_EXE_damn"))
        .arg("dvm")
        .arg(&path)
        .output()
        .expect("failed to start DAMN executable");
    let _ = fs::remove_file(path);
    output
}

fn assert_dvm_output(source: &str, expected: &str) {
    let output = run_dvm(source);
    assert!(
        output.status.success(),
        "DVM execution failed.\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

#[test]
fn dvm_executes_arithmetic() {
    assert_dvm_output("print(10 + 20)", "30\n");
}

#[test]
fn dvm_executes_variables_and_assignment() {
    assert_dvm_output("let total = 10\ntotal = total + 5\nprint(total)", "15\n");
}

#[test]
fn dvm_executes_string_concatenation() {
    assert_dvm_output("print(\"DAM\" + \"N\")", "DAMN\n");
}

#[test]
fn dvm_executes_if_else() {
    let source = "let score = 9\nif score > 5:\n    print(\"pass\")\nelse:\n    print(\"retry\")";
    assert_dvm_output(source, "pass\n");
}

#[test]
fn dvm_executes_while_loop() {
    let source = "let i = 0\nwhile i < 3:\n    print(i)\n    i = i + 1";
    assert_dvm_output(source, "0\n1\n2\n");
}

#[test]
fn dvm_executes_builtin_and_lists() {
    assert_dvm_output("print(len([4, 5, 6]))", "3\n");
}
