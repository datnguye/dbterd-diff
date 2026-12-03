use crate::common::{erd, link, table};
use dbterd_diff::data::{Erd, Status, Table};
use dbterd_diff::rules::compare::compare;
use dbterd_diff::ui::summary::summarize;

type Change<'a> = (&'a str, &'a str, Status);

fn columns(table: &Table) -> Vec<Change<'_>> {
    table
        .columns
        .iter()
        .map(|column| (column.name.as_str(), column.data_type.as_str(), column.status))
        .collect()
}

fn tables(erd: &Erd) -> Vec<(&str, Status)> {
    erd.tables.iter().map(|table| (table.name.as_str(), table.status)).collect()
}

#[test]
fn keeps_only_changed_tables_and_columns() {
    let base = erd(
        vec![
            table("same", &[("id", "int")]),
            table("gone", &[("id", "int")]),
            table("edited", &[("id", "int"), ("old_name", "int"), ("kind", "int")]),
        ],
        vec![],
    );
    let head = erd(
        vec![
            table("same", &[("id", "int")]),
            table("edited", &[("id", "int"), ("new_name", "int"), ("kind", "text")]),
            table("new", &[("unknown", "unknown")]),
        ],
        vec![],
    );
    let changes = compare(&base, &head);

    assert_eq!(
        tables(&changes),
        [("gone", Status::Removed), ("edited", Status::Changed), ("new", Status::Added)]
    );
    assert_eq!(columns(&changes.tables[0]), [("id", "int", Status::Removed)]);
    assert_eq!(
        columns(&changes.tables[1]),
        [
            ("old_name", "int", Status::Removed),
            ("kind", "int → text", Status::Changed),
            ("new_name", "int", Status::Added),
        ]
    );
    assert_eq!(columns(&changes.tables[2]), []);
}

#[test]
fn ignores_types_known_on_one_side_and_renamed_entities() {
    let base = erd(vec![table("a", &[("id", "unknown")])], vec![]);
    let mut head = erd(vec![table("a", &[("id", "int")])], vec![]);
    head.tables[0].name = "another name format".to_string();
    assert!(compare(&base, &head).tables.is_empty());
}

#[test]
fn shows_both_tables_of_a_changed_relationship() {
    let all = vec![
        table("dim", &[("id", "int"), ("other", "int")]),
        table("fct", &[("dim_id", "int"), ("other", "int")]),
        table("far", &[("id", "int")]),
    ];
    let new_link = link(("fct", "dim_id"), ("dim", "id"));
    let kept_link = link(("fct", "other"), ("far", "id"));
    let missing_table = link(("fct", "dim_id"), ("missing", "id"));
    let base = erd(all.clone(), vec![kept_link.clone()]);
    let head = erd(all, vec![kept_link, new_link, missing_table]);
    let changes = compare(&base, &head);

    assert_eq!(tables(&changes), [("dim", Status::Unchanged), ("fct", Status::Unchanged)]);
    assert_eq!(columns(&changes.tables[0]), [("id", "int", Status::Unchanged)]);
    assert_eq!(columns(&changes.tables[1]), [("dim_id", "int", Status::Unchanged)]);
    assert_eq!(changes.relationships.len(), 1);
    assert_eq!(changes.relationships[0].status, Status::Added);
}

#[test]
fn a_new_cardinality_changes_the_relationship() {
    let all = vec![table("dim", &[("id", "int")]), table("fct", &[("dim_id", "int")])];
    let base = erd(all.clone(), vec![link(("fct", "dim_id"), ("dim", "id"))]);
    let mut head = base.clone();
    head.relationships[0].cardinality = "11".to_string();
    let changes = compare(&base, &head);
    assert_eq!(changes.relationships[0].status, Status::Changed);
    assert!(summarize(&changes).contains("| changed | `fct` → `dim` | cardinality on `dim_id` |"));
}

#[test]
fn ignores_relationships_to_missing_tables() {
    let all = vec![table("fct", &[("dim_id", "int")])];
    let head = erd(all.clone(), vec![link(("fct", "dim_id"), ("missing", "id"))]);
    assert!(compare(&erd(all, vec![]), &head).tables.is_empty());
}
