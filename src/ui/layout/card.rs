//! The size and place of a table in the diagram.

use crate::data::{TYPE_CHANGE, Table};

pub const HEADER_HEIGHT: f64 = 40.0;
pub const PADDING: f64 = 16.0;
pub const ROW_PITCH: f64 = 20.0;
const ROW_TOP: f64 = 46.0;
const ROW_BOTTOM: f64 = 10.0;
const MIN_WIDTH: f64 = 200.0;
const TITLE_CHAR_WIDTH: f64 = 9.0;
const ROW_CHAR_WIDTH: f64 = 6.5;
const ROW_SPARE_CHARS: usize = 8;
const MAX_TYPE_CHARS: usize = 36;

#[derive(Clone, Copy, Debug, Default)]
pub struct Card {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// Where the column of tables this card is in ends, which can be past the card.
    pub column_end: f64,
}

impl Card {
    /// Lanes are cards without a size.
    pub(super) fn is_lane(&self) -> bool {
        self.height == 0.0
    }

    /// The vertical middle of a column row.
    pub fn row(&self, index: usize) -> f64 {
        self.y + ROW_TOP + ROW_PITCH * (index as f64 + 0.5)
    }
}

/// Cut long types, so that one nested type does not stretch the whole card.
pub fn shorten(data_type: &str) -> String {
    let cut = |part: &str| match part.char_indices().nth(MAX_TYPE_CHARS) {
        Some((end, _)) => format!("{}…", &part[..end]),
        None => part.to_string(),
    };
    data_type.split(TYPE_CHANGE).map(cut).collect::<Vec<_>>().join(TYPE_CHANGE)
}

pub(super) fn measure(table: &Table) -> Card {
    let chars = |text: &str| text.chars().count();
    let longest = table
        .columns
        .iter()
        .map(|column| chars(&column.name) + chars(&shorten(&column.data_type)) + ROW_SPARE_CHARS)
        .max()
        .unwrap_or(0) as f64;
    let title = (chars(&table.name) + 2) as f64 * TITLE_CHAR_WIDTH;
    let width = (title.max(longest * ROW_CHAR_WIDTH) + 2.0 * PADDING).max(MIN_WIDTH);
    let height = ROW_TOP + ROW_PITCH * table.columns.len() as f64 + ROW_BOTTOM;
    Card { width, height, ..Card::default() }
}
