//! Place each connected group, and pack the groups into one screen-shaped canvas.

use super::card::Card;
use super::columns::{ASPECT, COLUMN_GAP, stack};

const GROUP_GAP: f64 = 48.0;

struct Group {
    cards: Vec<(usize, Card)>,
    width: f64,
    height: f64,
}

fn place(columns: &[Vec<usize>], sizes: &[Card]) -> Group {
    let half = columns.iter().map(|column| stack(column, sizes).1).fold(0.0, f64::max);
    let mut cards = Vec::new();
    let mut x = 0.0;
    for column in columns {
        let width = column.iter().map(|&node| sizes[node].width).fold(0.0, f64::max);
        for (&node, top) in column.iter().zip(stack(column, sizes).0) {
            cards.push((node, Card { x, y: top + half, column_end: x + width, ..sizes[node] }));
        }
        x += width + COLUMN_GAP;
    }
    Group { cards, width: x - COLUMN_GAP, height: half * 2.0 }
}

/// Fill shelves from left to right: connected groups first, then single tables, each tallest first.
pub(super) fn pack(groups: &[Vec<Vec<usize>>], sizes: &[Card]) -> Vec<Card> {
    let mut groups: Vec<Group> = groups.iter().map(|columns| place(columns, sizes)).collect();
    let is_single = |group: &Group| group.cards.len() == 1;
    groups.sort_by(|a, b| {
        is_single(a).cmp(&is_single(b)).then_with(|| b.height.total_cmp(&a.height))
    });
    let area: f64 =
        groups.iter().map(|group| (group.width + GROUP_GAP) * (group.height + GROUP_GAP)).sum();
    let canvas_width =
        groups.iter().map(|group| group.width).fold((area * ASPECT).sqrt(), f64::max);

    let mut placed = vec![Card::default(); sizes.len()];
    let (mut left, mut top, mut shelf_height, mut has_singles) = (0.0, 0.0, 0.0, false);
    for group in groups {
        let starts_singles = is_single(&group) && !has_singles;
        has_singles = is_single(&group);
        if left > 0.0 && (starts_singles || left + group.width > canvas_width) {
            top += shelf_height + GROUP_GAP;
            left = 0.0;
        }
        if left == 0.0 {
            shelf_height = group.height;
        }
        for (node, card) in group.cards {
            let (x, y) = (card.x + left, card.y + top);
            placed[node] = Card { x, y, column_end: card.column_end + left, ..card };
        }
        left += group.width + GROUP_GAP;
    }
    placed
}
