//! Pair up the items of 2 lists.

use crate::data::Status;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

pub(super) struct Match<'a, T> {
    pub(super) before: &'a T,
    pub(super) after: &'a T,
    pub(super) status: Status,
}

/// Match the items of both sides by key, in base order, then the added ones in head order.
pub(super) fn match_items<'a, T, K: Eq + Hash>(
    base: &'a [T],
    head: &'a [T],
    key: impl Fn(&'a T) -> K,
) -> Vec<Match<'a, T>> {
    let heads: HashMap<K, &T> = head.iter().map(|item| (key(item), item)).collect();
    let bases: HashSet<K> = base.iter().map(&key).collect();
    let kept = base.iter().map(|before| match heads.get(&key(before)) {
        Some(after) => Match { before, after, status: Status::Unchanged },
        None => Match { before, after: before, status: Status::Removed },
    });
    let added = head.iter().filter(|item| !bases.contains(&key(item))).map(|item| Match {
        before: item,
        after: item,
        status: Status::Added,
    });
    kept.chain(added).collect()
}
