//! The markdown text for a pull request comment.

use super::tally::tally;
use crate::data::{Erd, Status, Table};

/// GitHub rejects comments over 65,536 characters.
pub const MAX_LENGTH: usize = 60_000;
const ROOM_FOR_REST: usize = 100;
const MAX_COLUMNS: usize = 20;

fn code(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("`{}`", line.replace('`', "'").replace('|', "\\|"))
}

fn count(number: usize, noun: &str) -> String {
    format!("{number} {noun}{}", if number == 1 { "" } else { "s" })
}

fn describe_columns(table: &Table) -> String {
    if table.status != Status::Changed {
        return count(table.columns.len(), "column");
    }
    let changes = table.columns.iter().filter(|column| column.status != Status::Unchanged);
    let rest = changes.clone().count().saturating_sub(MAX_COLUMNS);
    let mut descriptions: Vec<String> = changes
        .take(MAX_COLUMNS)
        .map(|column| {
            let text = format!("{} {}", column.status.word(), code(&column.name));
            match column.status {
                Status::Changed => format!("{text} ({})", code(&column.data_type)),
                _ => text,
            }
        })
        .collect();
    if rest > 0 {
        descriptions.push(format!("and {rest} more"));
    }
    descriptions.join(", ")
}

fn count_statuses(label: &str, counts: [(Status, usize); 3]) -> Option<String> {
    let counts: Vec<String> = counts
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(status, count)| format!("{count} {}", status.word()))
        .collect();
    (!counts.is_empty()).then(|| format!("{label}: {}", counts.join(", ")))
}

/// Summarise a compared ERD, riskiest changes first so that only the safest are left out.
pub fn summarize(erd: &Erd) -> String {
    let tables =
        erd.tables.iter().map(|table| (table.status, code(&table.name), describe_columns(table)));
    let relationships = erd.relationships.iter().zip(erd.ends()).map(|(item, (from, to))| {
        let (from, to) = (&erd.tables[from].name, &erd.tables[to].name);
        let what = format!("{} → {}", code(from), code(to));
        let prefix = if item.status == Status::Changed { "cardinality " } else { "" };
        (item.status, what, format!("{prefix}on {}", code(&item.from_columns.join(", "))))
    });
    let mut rows: Vec<_> =
        tables.chain(relationships).filter(|(status, _, _)| *status != Status::Unchanged).collect();
    rows.sort_by_key(|(status, _, _)| *status);
    if rows.is_empty() {
        return "### ERD changes\n\nNone.\n".to_string();
    }

    let counts: Vec<String> = [
        count_statuses("Tables", tally(erd.tables.iter().map(|table| table.status))),
        count_statuses("Relationships", tally(erd.relationships.iter().map(|item| item.status))),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut summary = format!(
        "### ERD changes\n\n{}\n\n| Change | What | Details |\n|---|---|---|\n",
        counts.join(" · ")
    );
    for (index, (status, what, details)) in rows.iter().enumerate() {
        let row = format!("| {} | {what} | {details} |\n", status.word());
        if summary.len() + row.len() > MAX_LENGTH - ROOM_FOR_REST {
            let rest = rows.len() - index;
            return format!("{summary}\n…and {rest} more, see the full diagram.\n");
        }
        summary.push_str(&row);
    }
    summary
}
