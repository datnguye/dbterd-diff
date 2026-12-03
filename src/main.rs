use dbterd_diff::data::files::{read_erd, write_report};
use dbterd_diff::rules::compare::compare;
use dbterd_diff::ui::{page::render, summary::summarize};
use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "Usage: dbterd-diff <base.json> <head.json> [output-dir]";

fn run(base: &Path, head: &Path, output_dir: &Path) -> Result<(), String> {
    let changes = compare(&read_erd(base)?, &read_erd(head)?);
    write_report(&output_dir.join("erd-diff.html"), &render(&changes))?;
    write_report(&output_dir.join("erd-diff.md"), &summarize(&changes))
}

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let result = match args.as_slice() {
        [base, head] => run(base.as_ref(), head.as_ref(), ".".as_ref()),
        [base, head, output_dir] => run(base.as_ref(), head.as_ref(), output_dir.as_ref()),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(message) = result {
        eprintln!("{message}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
