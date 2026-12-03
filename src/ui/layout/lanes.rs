//! Keep room between the tables for lines that cross a whole column.

use super::card::Card;
use crate::data::Status;
use std::collections::HashMap;

pub(super) struct Lanes {
    /// The lanes each relationship runs through, or none when it closes a loop.
    pub(super) routes: Vec<Option<Vec<usize>>>,
    /// Pairs of linked items in neighbouring columns.
    pub(super) steps: Vec<(usize, usize)>,
}

/// Add lanes to the columns; lines of one table share a lane when their status is the same.
pub(super) fn add_lanes(
    ends: &[(usize, usize)],
    statuses: &[Status],
    groups: &mut [Vec<Vec<usize>>],
    sizes: &mut Vec<Card>,
) -> Lanes {
    let mut place = vec![(0, 0); sizes.len()];
    for (group, columns) in groups.iter().enumerate() {
        for (column, nodes) in columns.iter().enumerate() {
            nodes.iter().for_each(|&node| place[node] = (group, column));
        }
    }
    let mut lanes = HashMap::new();
    let mut result = Lanes { routes: Vec::new(), steps: Vec::new() };
    for (&(child, parent), &status) in ends.iter().zip(statuses) {
        let ((group, start), (_, end)) = (place[parent], place[child]);
        if end <= start {
            result.routes.push(None);
            continue;
        }
        let mut previous = parent;
        let mut route = Vec::new();
        for (column, items) in groups[group].iter_mut().enumerate().take(end).skip(start + 1) {
            let lane = *lanes.entry((parent, status, column)).or_insert_with(|| {
                sizes.push(Card::default());
                items.push(sizes.len() - 1);
                sizes.len() - 1
            });
            result.steps.push((previous, lane));
            route.push(lane);
            previous = lane;
        }
        result.steps.push((previous, child));
        result.routes.push(Some(route));
    }
    result
}
