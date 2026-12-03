use dbterd_diff::data::{Column, Erd, Relationship, Table};

pub fn table(name: &str, columns: &[(&str, &str)]) -> Table {
    let columns = columns
        .iter()
        .map(|(name, data_type)| Column {
            name: name.to_string(),
            data_type: data_type.to_string(),
            ..Column::default()
        })
        .collect();
    Table { id: format!("model.{name}"), name: name.to_string(), columns, ..Table::default() }
}

/// A relationship from `table.column` to the `table.column` it references.
pub fn link(from: (&str, &str), to: (&str, &str)) -> Relationship {
    Relationship {
        from_id: format!("model.{}", from.0),
        to_id: format!("model.{}", to.0),
        from_columns: vec![from.1.to_string()],
        to_columns: vec![to.1.to_string()],
        cardinality: "n1".to_string(),
        ..Relationship::default()
    }
}

pub fn erd(tables: Vec<Table>, relationships: Vec<Relationship>) -> Erd {
    Erd { tables, relationships }
}

/// `count` tables where each one references the table a tenth of its number.
pub fn big_erd(count: usize) -> Erd {
    let names: Vec<String> = (0..count).map(|index| format!("model_{index}")).collect();
    let tables =
        names.iter().map(|name| table(name, &[("id", "int"), ("parent", "int")])).collect();
    let links =
        (10..count).map(|index| link((&names[index], "parent"), (&names[index / 10], "id")));
    erd(tables, links.collect())
}
