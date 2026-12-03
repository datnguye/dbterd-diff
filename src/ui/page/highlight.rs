//! What lights up when a reader picks a table, column or line, as CSS so the page needs no script.

use super::anchor::Anchors;
use crate::data::Erd;
use std::collections::{BTreeMap, BTreeSet};

const FADE: &str = "svg:has(g:focus) g[id^=\"r\"] { opacity: calc(.1 + var(--lit, 0)); }
svg:has(g:focus) g[id^=\"t\"] { opacity: calc(.3 + var(--near, 0)); }
";

/// Browsers check every rule against the whole page on each pick, which takes seconds past this.
const MAX_CHECKS: usize = 1_000_000;

#[derive(Default)]
struct Linked {
    /// Selectors of the lines, columns and index entries to light up.
    lit: BTreeSet<String>,
    /// Selectors of the tables to keep bright.
    near: BTreeSet<String>,
}

/// What each pickable id is linked to.
pub(super) struct Highlights(BTreeMap<String, Linked>);

impl Highlights {
    pub(super) fn new(erd: &Erd, anchors: &Anchors) -> Highlights {
        let columns_of = |table: usize, names: &[String]| -> Vec<String> {
            let columns = erd.tables[table].columns.iter().enumerate();
            let joined = columns.filter(|(_, column)| names.contains(&column.name));
            joined.map(|(row, _)| anchors.columns[table][row].clone()).collect()
        };
        let mut highlights = Highlights(BTreeMap::new());
        for id in &anchors.tables {
            highlights.link(id, [format!("#i-{id}")], []);
        }
        for ((item, line), (from, to)) in
            erd.relationships.iter().zip(&anchors.lines).zip(erd.ends())
        {
            let from_columns = columns_of(from, &item.from_columns);
            let to_columns = columns_of(to, &item.to_columns);
            let tables = [from, to].map(|table| format!("#{}", anchors.tables[table]));
            let ends = from_columns.iter().chain(&to_columns).map(|id| format!("#{id}"));
            highlights.link(line, ends.chain([format!("#i-{line}")]), tables.clone());
            for (table, picked, others) in
                [(from, &from_columns, &to_columns), (to, &to_columns, &from_columns)]
            {
                for id in picked.iter().chain([&anchors.tables[table]]) {
                    let lit = others.iter().chain([line]).map(|id| format!("#{id}"));
                    highlights.link(id, lit, tables.clone());
                }
            }
        }
        highlights
    }

    fn link(
        &mut self,
        id: &str,
        lit: impl IntoIterator<Item = String>,
        near: impl IntoIterator<Item = String>,
    ) {
        let linked = self.0.entry(id.to_string()).or_default();
        linked.lit.extend(lit);
        linked.near.extend(near);
    }

    pub(super) fn has_links(&self, id: &str) -> bool {
        self.0.contains_key(id)
    }

    /// The rules, or none when there are too many to stay fast.
    pub(super) fn render(&self, columns: usize) -> Option<String> {
        if self.0.len() * columns > MAX_CHECKS {
            return None;
        }
        let join = |ids: &BTreeSet<String>| ids.iter().cloned().collect::<Vec<_>>().join(", ");
        let rules = self.0.iter().map(|(id, Linked { lit, near })| {
            let near = match near.is_empty() {
                true => String::new(),
                false => format!(" {} {{ --near: 1; }}", join(near)),
            };
            format!("body:has(#{id}:focus) {{ {} {{ --lit: 1; }}{near} }}\n", join(lit))
        });
        Some(FADE.to_string() + &rules.collect::<String>())
    }
}
