//! A relationship as an SVG line between 2 column rows.

use super::anchor::render_anchor;
use super::escape;
use crate::data::{Relationship, Table};
use crate::ui::layout::Route;

const LOOP_BEND: f64 = 40.0;

/// The cardinality at the referenced end, then at the referencing end.
fn ends(cardinality: &str) -> (&'static str, &'static str) {
    match cardinality {
        "0n" => ("N", "0..N"),
        "1n" => ("N", "1"),
        "01" => ("1", "0..N"),
        "11" => ("1", "1"),
        "nn" => ("N", "N"),
        _ => ("1", "N"),
    }
}

fn draw(route: &Route) -> String {
    let start = &route.runs[0];
    let mut path = format!("M{} {}", start.from, start.y);
    for pair in route.runs.windows(2) {
        let (left, right) = (&pair[0], &pair[1]);
        let (leave, arrive) = if route.closes_loop {
            let bend = left.to.max(right.from) + LOOP_BEND;
            (bend, bend)
        } else {
            let middle = (left.to + right.from) / 2.0;
            (middle, middle)
        };
        path += &format!(
            " H{} C{leave} {} {arrive} {} {} {}",
            left.to, left.y, right.y, right.from, right.y
        );
    }
    path
}

pub(super) fn render_line(
    id: &str,
    item: &Relationship,
    route: &Route,
    parent: &Table,
    child: &Table,
) -> String {
    let (start, end) = (&route.runs[0], &route.runs[route.runs.len() - 1]);
    let end_side = if route.closes_loop { 1.0 } else { -1.0 };
    let (start_label, end_label) = ends(&item.cardinality);
    let status = item.status;
    let title = escape(&format!(
        "{}.{} → {}.{} {}",
        child.name,
        item.from_columns.join(", "),
        parent.name,
        item.to_columns.join(", "),
        status.word()
    ));
    let path = draw(route);
    format!(
        "<g id=\"{id}\" class=\"{}\" tabindex=\"-1\"><title>{}</title>\
         <path class=\"glow\" d=\"{path}\"/><path class=\"line\" d=\"{path}\"/>\
         <text class=\"end\" x=\"{}\" y=\"{}\">{start_label}</text>\
         <text class=\"end\" x=\"{}\" y=\"{}\">{end_label}</text>\
         <text class=\"sign\" x=\"{}\" y=\"{}\">{}</text>{}</g>\n",
        status.word(),
        title.trim_end(),
        start.from + 12.0,
        start.y - 4.0,
        end.from + end_side * 12.0,
        end.y - 4.0,
        end.from + end_side * 26.0,
        end.y - 4.0,
        status.sign(),
        render_anchor(id, start.from + 28.0, start.y - 4.0)
    )
}
