//! The part of dbterd's ERD payload the comparison reads.

use super::Status;
use serde::Deserialize;
use std::collections::HashMap;

/// dbterd's placeholder for a column name or type it does not know.
pub const UNKNOWN: &str = "unknown";

/// Joins both types of a column whose type changed.
pub const TYPE_CHANGE: &str = " → ";

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Column {
    pub name: String,
    pub data_type: String,
    #[serde(default)]
    pub is_primary_key: bool,
    #[serde(default)]
    pub is_foreign_key: bool,
    #[serde(skip)]
    pub status: Status,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Table {
    pub id: String,
    pub name: String,
    pub columns: Vec<Column>,
    #[serde(skip)]
    pub status: Status,
}

/// A link from the columns of one table to the columns of the table it references.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Relationship {
    pub from_id: String,
    pub to_id: String,
    pub from_columns: Vec<String>,
    pub to_columns: Vec<String>,
    pub cardinality: String,
    #[serde(skip)]
    pub status: Status,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Erd {
    #[serde(rename = "nodes")]
    pub tables: Vec<Table>,
    #[serde(rename = "edges")]
    pub relationships: Vec<Relationship>,
}

impl Erd {
    /// The indexes of the (referencing, referenced) tables of each relationship.
    pub fn ends(&self) -> Vec<(usize, usize)> {
        let indexes: HashMap<&String, usize> =
            self.tables.iter().enumerate().map(|(index, table)| (&table.id, index)).collect();
        let links = self.relationships.iter();
        links.map(|item| (indexes[&item.from_id], indexes[&item.to_id])).collect()
    }
}
