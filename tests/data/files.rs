use dbterd_diff::data::files::{read_erd, write_report};
use std::path::Path;

#[test]
fn reads_what_dbterd_writes() {
    let erd = read_erd(Path::new("tests/fixtures/base.json")).unwrap();
    let customers = erd.tables.iter().find(|table| table.name == "dim_customer").unwrap();
    assert_eq!(customers.id, "model.acme.dim_customer");
    assert_eq!(customers.columns[0].name, "customer_key");
    assert!(!erd.relationships.is_empty());
}

#[test]
fn names_the_file_it_cannot_use() {
    let missing = Path::new("missing/file");
    let invalid = Path::new("Cargo.toml");
    assert!(read_erd(missing).unwrap_err().starts_with("missing/file: "));
    assert!(read_erd(invalid).unwrap_err().starts_with("Cargo.toml: "));
    assert!(write_report(missing, "").unwrap_err().starts_with("missing/file: "));
}
