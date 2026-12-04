//! Rust breakage rule helpers: members_of_pairs, DERIVABLE, newly_deprecated, params_text and
//! others.

use crate::ir::schema::SymbolRow;
use std::collections::{HashMap, HashSet};

use super::*;

/// The members of each public trait or enum that exist on both sides, keyed by the container.
pub(crate) fn members_of_pairs<'a>(
    old: &'a Side,
    new: &'a Side,
    container_kinds: &[&str],
) -> Vec<(&'a Symbol, &'a Symbol, &'a Symbol)> {
    let containers: HashMap<&str, (&Symbol, &Symbol)> = pairs_of(old, new, container_kinds)
        .into_iter()
        .map(|(o, n)| (o.qualified.as_str(), (o, n)))
        .collect();
    new.symbols
        .iter()
        .filter_map(|m| {
            let parent = m.parent.as_deref()?;
            let (o, n) = containers.get(parent)?;
            Some((*o, *n, m))
        })
        .collect()
}

/// The std traits that `#[derive]` writes, by last path segment.
pub(crate) const DERIVABLE: [&str; 9] = [
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Hash",
    "PartialEq",
    "Eq",
    "PartialOrd",
    "Ord",
];

/// A symbol that became deprecated between the snapshots.
pub(crate) fn newly_deprecated<'a>(
    old: &'a Side,
    new: &'a Side,
    kinds: &[&str],
) -> Vec<&'a Symbol> {
    pairs_of(old, new, kinds)
        .into_iter()
        .filter(|(o, n)| !o.deprecated && n.deprecated)
        .map(|(_, n)| n)
        .collect()
}

/// The parameters of a function or method, by position; empty when it has none recorded.
pub(crate) fn params_text<'a>(side: &'a Side, qualified: &str) -> &'a [(String, Option<String>)] {
    side.params.get(qualified).map_or(&[], Vec::as_slice)
}

/// The public set: a symbol is public when its own visibility and every enclosing symbol's are
/// public. A parent that is not in the snapshot makes its children non-public.
pub(crate) fn public_ids(rows: &[SymbolRow]) -> HashSet<i64> {
    let by_id: HashMap<i64, &SymbolRow> = rows.iter().map(|r| (r.id, r)).collect();
    let mut memo = HashMap::new();
    rows.iter()
        .filter(|r| is_public(r.id, &by_id, &mut memo))
        .map(|r| r.id)
        .collect()
}
