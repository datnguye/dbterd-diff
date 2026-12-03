//! The panel beside the diagram: statistics, then a link to every change.

use super::anchor::Anchors;
use super::escape;
use crate::data::{Erd, Status, Table};
use crate::ui::tally::tally;

fn render_statistics(erd: &Erd) -> String {
    let columns = erd.tables.iter().flat_map(|table| &table.columns);
    let rows = [
        ("Tables", tally(erd.tables.iter().map(|table| table.status))),
        ("Columns", tally(columns.map(|column| column.status))),
        ("Relationships", tally(erd.relationships.iter().map(|item| item.status))),
    ];
    let heads = rows[0].1.iter().map(|(status, _)| {
        format!(
            "<th class=\"{0}\" scope=\"col\" aria-label=\"{0}\">{1}</th>",
            status.word(),
            status.sign()
        )
    });
    let body = rows.iter().map(|(label, counts)| {
        let cells = counts.iter().map(|(status, count)| {
            let class = if *count == 0 { "" } else { status.word() };
            format!("<td class=\"{class}\">{count}</td>")
        });
        format!("<tr><th scope=\"row\">{label}</th>{}</tr>\n", cells.collect::<String>())
    });
    format!(
        "<table>\n<tr><th scope=\"row\"></th>{}</tr>\n{}</table>\n",
        heads.collect::<String>(),
        body.collect::<String>()
    )
}

/// The column changes of a changed table, such as `−1 +4`.
fn render_column_counts(table: &Table) -> String {
    if table.status != Status::Changed {
        return String::new();
    }
    let counts = tally(table.columns.iter().map(|column| column.status));
    let parts = counts.iter().filter(|(_, count)| *count > 0).map(|(status, count)| {
        format!(" <b class=\"{}\">{}{count}</b>", status.word(), status.sign())
    });
    format!("<span>{}</span>", parts.collect::<String>())
}

pub(super) fn render_index(erd: &Erd, anchors: &Anchors) -> String {
    if erd.tables.is_empty() {
        return "<p>No changes.</p>\n".to_string();
    }
    let tables = erd.tables.iter().zip(&anchors.tables).map(|(table, id)| {
        let text = format!("{}{}", escape(&table.name), render_column_counts(table));
        (table.status, id, text)
    });
    let relationships = erd
        .relationships
        .iter()
        .zip(&anchors.lines)
        .zip(erd.ends())
        .filter(|((item, _), _)| item.status != Status::Unchanged)
        .map(|((item, id), (from, to))| {
            let text = format!("{} → {}", erd.tables[from].name, erd.tables[to].name);
            (item.status, id, escape(&text))
        });
    let entries: Vec<_> = tables.chain(relationships).collect();
    let groups = [
        (Status::Removed, "removed", "− Removed"),
        (Status::Changed, "changed", "~ Changed"),
        (Status::Added, "added", "+ Added"),
        (Status::Unchanged, "unchanged", "Connected, unchanged"),
    ];
    let sections = groups.iter().map(|(status, id, heading)| {
        let links: Vec<String> = entries
            .iter()
            .filter(|(found, _, _)| found == status)
            .map(|(_, anchor, text)| format!("<li><a id=\"i-{anchor}\" href=\"#{anchor}\">{text}</a></li>\n"))
            .collect();
        match links.len() {
            0 => String::new(),
            count => format!(
                "<details id=\"{id}\"{}>\n<summary class=\"{}\"><h2>{heading} <a class=\"anchor\" href=\"#{id}\" title=\"Link to this\">¶</a>\
                 <small>{count}</small></h2></summary>\n\
                 <ul>\n{}</ul>\n</details>\n",
                if *status == Status::Unchanged { "" } else { " open" },
                status.word(),
                links.concat()
            ),
        }
    });
    format!("{}{}", render_statistics(erd), sections.collect::<String>())
}
