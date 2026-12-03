//! Drop everything a reviewer does not need to see.

use crate::data::{Erd, Relationship, Status, Table};
use std::collections::HashSet;

/// Keep the changes, plus the tables and columns they connect to.
pub(super) fn keep_changes(mut tables: Vec<Table>, mut relationships: Vec<Relationship>) -> Erd {
    let known: HashSet<&String> = tables.iter().map(|table| &table.id).collect();
    relationships.retain(|item| known.contains(&item.from_id) && known.contains(&item.to_id));

    let touched: HashSet<String> = relationships
        .iter()
        .filter(|item| item.status != Status::Unchanged)
        .flat_map(|item| [item.from_id.clone(), item.to_id.clone()])
        .collect();
    tables.retain(|table| table.status != Status::Unchanged || touched.contains(&table.id));

    let kept: HashSet<&String> = tables.iter().map(|table| &table.id).collect();
    relationships.retain(|item| kept.contains(&item.from_id) && kept.contains(&item.to_id));

    let joined: HashSet<(&String, &String)> = relationships
        .iter()
        .flat_map(|item| {
            let from = item.from_columns.iter().map(|column| (&item.from_id, column));
            from.chain(item.to_columns.iter().map(|column| (&item.to_id, column)))
        })
        .collect();
    for table in &mut tables {
        let id = &table.id;
        table.columns.retain(|column| {
            column.status != Status::Unchanged || joined.contains(&(id, &column.name))
        });
    }
    Erd { tables, relationships }
}
