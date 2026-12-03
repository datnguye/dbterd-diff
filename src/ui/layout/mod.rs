//! Place the tables and lines of an ERD: cards never overlap and references read left to right.

mod card;
mod columns;
mod graph;
mod lanes;
mod pack;

pub use card::{Card, HEADER_HEIGHT, PADDING, ROW_PITCH, shorten};

use crate::data::{Erd, Status, Table};
use card::measure;
use graph::{connected_groups, rank};
use lanes::add_lanes;

/// A horizontal part of a line.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub from: f64,
    pub to: f64,
    pub y: f64,
}

/// A line from the referenced table to the referencing one; curves join its runs.
pub struct Route {
    pub runs: Vec<Run>,
    pub closes_loop: bool,
}

/// The card of each table and the route of each relationship, in ERD order.
pub struct Layout {
    pub cards: Vec<Card>,
    pub routes: Vec<Route>,
}

fn row_y(table: &Table, card: &Card, columns: &[String]) -> f64 {
    let found = table.columns.iter().position(|column| columns.first() == Some(&column.name));
    found.map_or(card.y + HEADER_HEIGHT / 2.0, |index| card.row(index))
}

pub fn lay_out(erd: &Erd) -> Layout {
    let mut sizes: Vec<Card> = erd.tables.iter().map(measure).collect();
    let ends = erd.ends();
    let mut children = vec![Vec::new(); sizes.len()];
    let mut neighbours = children.clone();
    for &(child, parent) in &ends {
        children[parent].push(child);
        neighbours[parent].push(child);
        neighbours[child].push(parent);
    }
    let ranks = rank(&children);
    let mut groups: Vec<Vec<Vec<usize>>> = connected_groups(&neighbours)
        .iter()
        .map(|group| columns::split(group, &ranks, &sizes))
        .collect();
    let statuses: Vec<Status> = erd.relationships.iter().map(|item| item.status).collect();
    let lanes = add_lanes(&ends, &statuses, &mut groups, &mut sizes);
    for group in &mut groups {
        columns::order(group, &lanes.steps, &sizes);
    }
    let mut cards = pack::pack(&groups, &sizes);

    let routes = erd.relationships.iter().zip(&ends).zip(&lanes.routes).map(
        |((item, &(child, parent)), route)| {
            let (start, end) = (&cards[parent], &cards[child]);
            let closes_loop = route.is_none();
            let start_x = start.x + start.width;
            let start_end = if closes_loop { start_x } else { start.column_end };
            let end_x = if closes_loop { end.x + end.width } else { end.x };
            let start_y = row_y(&erd.tables[parent], start, &item.to_columns);
            let end_y = row_y(&erd.tables[child], end, &item.from_columns);
            let mut runs = vec![Run { from: start_x, to: start_end, y: start_y }];
            runs.extend(route.iter().flatten().map(|&lane| {
                let lane = &cards[lane];
                Run { from: lane.x, to: lane.column_end, y: lane.y }
            }));
            runs.push(Run { from: end_x, to: end_x, y: end_y });
            Route { runs, closes_loop }
        },
    );
    let routes = routes.collect();
    cards.truncate(erd.tables.len());
    Layout { cards, routes }
}
