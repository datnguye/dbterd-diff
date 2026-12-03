//! A table as an SVG card, its changed rows tinted like a code diff.

use super::anchor::{Anchors, render_anchor};
use super::escape;
use super::highlight::Highlights;
use crate::data::{Column, Status, Table, UNKNOWN};
use crate::ui::layout::{Card, HEADER_HEIGHT, PADDING, ROW_PITCH, shorten};

const BASELINE: f64 = 3.5;

fn render_column(
    column: &Column,
    card: &Card,
    id: &str,
    row: usize,
    highlights: &Highlights,
) -> String {
    let (x, middle) = (card.x, card.row(row));
    let baseline = middle + BASELINE;
    let sign = match column.status {
        Status::Unchanged => String::new(),
        status => format!(
            "<text class=\"sign\" x=\"{}\" y=\"{baseline}\">{}</text>",
            x + 5.0,
            status.sign()
        ),
    };
    let key = match column {
        Column { is_primary_key: true, .. } => "# ",
        Column { is_foreign_key: true, .. } => "→ ",
        _ => "",
    };
    let data_type = if column.data_type == UNKNOWN { "" } else { &column.data_type };
    let short_type = shorten(data_type);
    let full_type = match short_type == data_type {
        true => String::new(),
        false => format!("<title>{}</title>", escape(data_type)),
    };
    let focus =
        if highlights.has_links(id) { "tabindex=\"0\" role=\"button\"" } else { "tabindex=\"-1\"" };
    format!(
        "<g id=\"{id}\" class=\"{}\" {focus}>\
         <rect class=\"row\" x=\"{x}\" y=\"{}\" width=\"{}\" height=\"{ROW_PITCH}\"/>{sign}\
         <text class=\"label\" x=\"{}\" y=\"{baseline}\">{key}{}</text>\
         <text class=\"type\" x=\"{}\" y=\"{baseline}\">{}{full_type}</text>{}</g>\n",
        column.status.word(),
        middle - ROW_PITCH / 2.0,
        card.width,
        x + PADDING,
        escape(&column.name),
        x + card.width - PADDING,
        escape(&short_type),
        render_anchor(id, x + card.width - 5.0, baseline)
    )
}

pub(super) fn render_card(
    index: usize,
    table: &Table,
    card: &Card,
    anchors: &Anchors,
    highlights: &Highlights,
) -> String {
    let Card { x, y, width, height, .. } = card;
    let id = &anchors.tables[index];
    let title = format!("{} {}", table.status.sign(), escape(&table.name));
    let columns: String = table
        .columns
        .iter()
        .zip(&anchors.columns[index])
        .enumerate()
        .map(|(row, (column, id))| render_column(column, card, id, row, highlights))
        .collect();
    format!(
        "<g id=\"{id}\" class=\"{}\" tabindex=\"-1\">\
         <rect class=\"card\" x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"4\"/>\
         <rect class=\"head\" x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{HEADER_HEIGHT}\" rx=\"4\"/>\
         <text class=\"name\" x=\"{}\" y=\"{}\">{}</text>{}\n{columns}</g>\n",
        table.status.word(),
        x + PADDING,
        y + 25.0,
        title.trim_start(),
        render_anchor(id, x + width - 5.0, y + 25.0)
    )
}
