//! The static HTML page: an index of the changes beside an SVG diagram.

mod anchor;
mod card;
mod highlight;
mod index;
mod line;

use crate::data::{Erd, Status};
use crate::ui::layout::{Layout, lay_out};
use anchor::Anchors;
use card::render_card;
use highlight::Highlights;
use index::render_index;
use line::render_line;

const STYLE: &str = include_str!("style.css");
const MARGIN: f64 = 60.0;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Render a compared ERD as a page that needs no other file.
pub fn render(erd: &Erd) -> String {
    let Layout { cards, routes } = lay_out(erd);
    let anchors = Anchors::new(erd);
    let mut lines: Vec<(Status, String)> = erd
        .relationships
        .iter()
        .zip(&routes)
        .zip(&anchors.lines)
        .zip(erd.ends())
        .map(|(((item, route), id), (from, to))| {
            let line = render_line(id, item, route, &erd.tables[to], &erd.tables[from]);
            (item.status, line)
        })
        .collect();
    lines.sort_by_key(|(status, _)| std::cmp::Reverse(*status));
    let lines: String = lines.into_iter().map(|(_, line)| line).collect();
    let highlights = Highlights::new(erd, &anchors);
    let tables: String = erd
        .tables
        .iter()
        .zip(&cards)
        .enumerate()
        .map(|(index, (table, card))| render_card(index, table, card, &anchors, &highlights))
        .collect();
    let rules = highlights.render(erd.tables.iter().map(|table| table.columns.len()).sum());
    let hint = match rules {
        Some(_) => "Click a table, column or line to see what it connects to.",
        None => "This diff is too big to highlight connections.",
    };
    let width = cards.iter().map(|card| card.x + card.width).fold(0.0, f64::max) + 2.0 * MARGIN;
    let height = cards.iter().map(|card| card.y + card.height).fold(0.0, f64::max) + 2.0 * MARGIN;
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width\">\n<title>ERD changes</title>\n\
         <style>\n{STYLE}{}</style>\n</head>\n<body>\n<nav>\n<h1>ERD changes</h1>\n\
         <label><input type=\"checkbox\" id=\"fit\"> Fit diagram to window</label>\n\
         <p>{hint}</p>\n{}</nav>\n<main>\n\
         <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"-{MARGIN} -{MARGIN} {width} {height}\">\n{lines}{tables}</svg>\n</main>\n</body>\n</html>\n",
        rules.unwrap_or_default(),
        render_index(erd, &anchors)
    )
}
