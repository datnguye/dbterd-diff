mod common;
mod data;
mod rules;
mod ui;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/base.json");
const HEAD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/head.json");

fn run(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dbterd-diff")).args(args).current_dir(dir).output().unwrap()
}

fn new_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn writes_the_approved_output() {
    let (here, there) = (new_dir("here"), new_dir("there"));
    assert!(run(&[BASE, HEAD], &here).status.success());
    assert!(run(&[BASE, HEAD, there.to_str().unwrap()], &here).status.success());
    for name in ["erd-diff.html", "erd-diff.md"] {
        let approved = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/mockup").join(name);
        let approved = fs::read_to_string(approved).unwrap().replace("\r\n", "\n");
        for dir in [&here, &there] {
            let written = fs::read_to_string(dir.join(name)).unwrap().replace("\r\n", "\n");
            assert!(written == approved, "{name} differs from docs/mockup/{name}");
        }
    }
}

#[test]
fn names_the_file_it_cannot_use() {
    let dir = new_dir("errors");
    fs::write(dir.join("bad.json"), "{}").unwrap();
    for (args, file) in [
        (["missing.json", HEAD, "."], "missing.json"),
        ([BASE, "bad.json", "."], "bad.json"),
        ([BASE, HEAD, "missing"], "erd-diff.html"),
    ] {
        let output = run(&args, &dir);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr).contains(file));
    }
}

#[test]
fn shows_the_usage_for_wrong_arguments() {
    let output = run(&[BASE], &new_dir("usage"));
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("Usage: dbterd-diff"));
}
