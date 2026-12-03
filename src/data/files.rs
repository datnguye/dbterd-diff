//! Read ERDs and write reports, naming the file when it fails.

use super::Erd;
use std::fmt::Display;
use std::fs;
use std::path::Path;

fn name_file(path: &Path, error: impl Display) -> String {
    format!("{}: {error}", path.display())
}

pub fn read_erd(path: &Path) -> Result<Erd, String> {
    let text = fs::read_to_string(path).map_err(|error| name_file(path, error))?;
    serde_json::from_str(&text).map_err(|error| name_file(path, error))
}

pub fn write_report(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|error| name_file(path, error))
}
