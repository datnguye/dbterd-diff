//! Split the tables of one connected group into columns, and order each column.

use super::card::Card;

pub(super) const COLUMN_GAP: f64 = 140.0;
pub(super) const ASPECT: f64 = 16.0 / 9.0;
const MIN_FULL_HEIGHT: f64 = 2400.0;
const LANE_GAP: f64 = 10.0;
const CARD_GAP: f64 = 19.0;
const SWEEPS: usize = 8;

/// One column per rank, or more when the tables of a rank do not fit in one.
pub(super) fn split(group: &[usize], ranks: &[usize], sizes: &[Card]) -> Vec<Vec<usize>> {
    let area: f64 =
        group.iter().map(|&node| (sizes[node].width + COLUMN_GAP) * sizes[node].height).sum();
    let full_height = (area / ASPECT).sqrt().max(MIN_FULL_HEIGHT);
    let mut members = group.to_vec();
    members.sort_by_key(|&node| ranks[node]);
    let mut columns: Vec<Vec<usize>> = Vec::new();
    let mut height = 0.0;
    for node in members {
        height += sizes[node].height;
        match columns.last_mut() {
            Some(column) if ranks[column[0]] == ranks[node] && height <= full_height => {
                column.push(node);
            }
            _ => {
                columns.push(vec![node]);
                height = sizes[node].height;
            }
        }
    }
    columns
}

fn gap(above: &Card, below: &Card) -> f64 {
    let cards = [above, below].iter().filter(|card| !card.is_lane()).count();
    LANE_GAP + CARD_GAP * cards as f64
}

/// The top of each item when the column is centred on 0, and half its height.
pub(super) fn stack(column: &[usize], sizes: &[Card]) -> (Vec<f64>, f64) {
    let mut tops = vec![0.0];
    for pair in column.windows(2) {
        let (above, below) = (&sizes[pair[0]], &sizes[pair[1]]);
        tops.push(tops[tops.len() - 1] + above.height + gap(above, below));
    }
    let half = (tops[tops.len() - 1] + sizes[column[column.len() - 1]].height) / 2.0;
    (tops.iter().map(|top| top - half).collect(), half)
}

fn set_centres(column: &[usize], sizes: &[Card], centres: &mut [f64]) {
    for (&node, top) in column.iter().zip(stack(column, sizes).0) {
        centres[node] = top + sizes[node].height / 2.0;
    }
}

/// Move each item towards what it is linked to in the column before it, then after it, and so on.
pub(super) fn order(columns: &mut [Vec<usize>], links: &[(usize, usize)], sizes: &[Card]) {
    let mut centres = vec![0.0; sizes.len()];
    let (mut before, mut after) = (vec![Vec::new(); sizes.len()], vec![Vec::new(); sizes.len()]);
    for &(left, right) in links {
        before[right].push(left);
        after[left].push(right);
    }
    for column in columns.iter() {
        set_centres(column, sizes, &mut centres);
    }
    for sweep in 0..SWEEPS {
        let linked = if sweep % 2 == 0 { &before } else { &after };
        for step in 0..columns.len() {
            let index = if sweep % 2 == 0 { step } else { columns.len() - 1 - step };
            let column = &mut columns[index];
            let mut wanted: Vec<(f64, usize)> = column
                .iter()
                .map(|&node| match linked[node].len() {
                    0 => (centres[node], node),
                    count => {
                        let sum: f64 = linked[node].iter().map(|&other| centres[other]).sum();
                        (sum / count as f64, node)
                    }
                })
                .collect();
            wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
            *column = wanted.into_iter().map(|(_, node)| node).collect();
            set_centres(column, sizes, &mut centres);
        }
    }
}
