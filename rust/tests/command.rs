//! Runs the `ekgf` command.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn check(directory: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ekgf"))
        .arg("check")
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("the command runs")
}

#[test]
fn own_file_comes_first() {
    let directory = tempfile::tempdir().expect("a directory");
    fs::write(directory.path().join("Cargo.toml"), "").expect("written");
    let own = "[dependencies]\n\"acme/loans\" = \"2\"\n";
    fs::write(directory.path().join("ekgf.toml"), own).expect("written");
    let output = check(directory.path(), &[]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "ekgf.toml: 1 dependency\n  acme/loans 2\n"
    );
}

#[test]
fn errors_have_an_exit_code() {
    let directory = tempfile::tempdir().expect("a directory");
    let nothing = check(directory.path(), &[]);
    assert_eq!(nothing.status.code(), Some(1));
    let missing = check(directory.path(), &["missing.toml"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).starts_with("error: missing.toml: "));
}
