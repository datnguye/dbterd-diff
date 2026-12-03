//! Find what changed between 2 ERDs.

use super::keep::keep_changes;
use super::matching::{Match, match_items};
use crate::data::{Column, Erd, Relationship, Status, TYPE_CHANGE, Table, UNKNOWN};

fn compare_columns(base: &[Column], head: &[Column]) -> Vec<Column> {
    match_items(base, head, |column| &column.name)
        .into_iter()
        .filter(|found| found.after.name != UNKNOWN)
        .map(|found| {
            let (old, new) = (&found.before.data_type, &found.after.data_type);
            let mut column = Column { status: found.status, ..found.after.clone() };
            if old != new && old != UNKNOWN && new != UNKNOWN {
                column.status = Status::Changed;
                column.data_type = [old.as_str(), new].join(TYPE_CHANGE);
            }
            column
        })
        .collect()
}

fn compare_table(found: Match<Table>) -> Table {
    let base = if found.status == Status::Added { &[][..] } else { &found.before.columns };
    let head = if found.status == Status::Removed { &[][..] } else { &found.after.columns };
    let columns = compare_columns(base, head);
    let has_changes = columns.iter().any(|column| column.status != Status::Unchanged);
    let status = match found.status {
        Status::Unchanged if has_changes => Status::Changed,
        status => status,
    };
    Table { columns, status, ..found.after.clone() }
}

/// Return only what changed, plus the tables and columns the changes connect to.
pub fn compare(base: &Erd, head: &Erd) -> Erd {
    let tables: Vec<Table> = match_items(&base.tables, &head.tables, |table| &table.id)
        .into_iter()
        .map(compare_table)
        .collect();
    let relationships: Vec<Relationship> =
        match_items(&base.relationships, &head.relationships, |item| {
            (&item.from_id, &item.to_id, &item.from_columns, &item.to_columns)
        })
        .into_iter()
        .map(|found| {
            let is_same = found.before.cardinality == found.after.cardinality;
            let status = if is_same { found.status } else { Status::Changed };
            Relationship { status, ..found.after.clone() }
        })
        .collect();
    keep_changes(tables, relationships)
}
