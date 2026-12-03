//! Link targets made of names, so that a copied link survives the next run.

use crate::data::Erd;
use std::collections::HashSet;

/// The id of each table, column and relationship, in ERD order.
pub(super) struct Anchors {
    pub(super) tables: Vec<String>,
    pub(super) columns: Vec<Vec<String>>,
    pub(super) lines: Vec<String>,
}

fn make_unique(id: &str, used: &mut HashSet<String>) -> String {
    let id: String =
        id.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '-' }).collect();
    let mut unique = id.clone();
    let mut number = 2;
    while !used.insert(unique.clone()) {
        unique = format!("{id}-{number}");
        number += 1;
    }
    unique
}

impl Anchors {
    pub(super) fn new(erd: &Erd) -> Anchors {
        let mut used = HashSet::new();
        let mut name = |id: String| make_unique(&id, &mut used);
        Anchors {
            tables: erd.tables.iter().map(|table| name(format!("t-{}", table.name))).collect(),
            columns: erd
                .tables
                .iter()
                .map(|table| {
                    let columns = table.columns.iter();
                    columns
                        .map(|column| name(format!("c-{}-{}", table.name, column.name)))
                        .collect()
                })
                .collect(),
            lines: erd
                .relationships
                .iter()
                .zip(erd.ends())
                .map(|(item, (from, to))| {
                    let (from, to) = (&erd.tables[from].name, &erd.tables[to].name);
                    let columns = item.from_columns.join("-");
                    name(format!("r-{from}-{columns}-{to}"))
                })
                .collect(),
        }
    }
}

/// A link to copy, shown when pointing at its item in the diagram.
pub(super) fn render_anchor(id: &str, x: f64, y: f64) -> String {
    format!(
        "<a class=\"anchor\" href=\"#{id}\" tabindex=\"-1\"><text x=\"{x}\" y=\"{y}\">¶</text></a>"
    )
}
