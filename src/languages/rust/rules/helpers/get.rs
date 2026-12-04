//! Rust breakage rule helpers: get, public_pairs, pairs_of, added and others.

use std::collections::HashSet;

use super::*;

/// Looks up the symbols and relations of one loaded snapshot by qualified name.
impl Side {
    pub(crate) fn get(&self, qualified: &str) -> Option<&Symbol> {
        self.index.get(qualified).map(|&i| &self.symbols[i])
    }
}

/// Both sides of every symbol that is public on both sides, keyed by qualified name.
pub(crate) fn public_pairs<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Symbol, &'a Symbol)> {
    old.symbols
        .iter()
        .filter(|s| old.public.contains(&s.qualified) && new.public.contains(&s.qualified))
        .filter_map(|o| new.get(&o.qualified).map(|n| (o, n)))
        .collect()
}

/// The public-on-both-sides pairs of one source kind.
pub(crate) fn pairs_of<'a>(
    old: &'a Side,
    new: &'a Side,
    kinds: &[&str],
) -> Vec<(&'a Symbol, &'a Symbol)> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, _)| kinds.contains(&o.source_kind.as_str()))
        .collect()
}

/// The new symbols that are not in the old snapshot, of one source kind, and public in the new.
pub(crate) fn added<'a>(old: &'a Side, new: &'a Side, kinds: &[&str]) -> Vec<&'a Symbol> {
    new.symbols
        .iter()
        .filter(|s| {
            kinds.contains(&s.source_kind.as_str())
                && new.public.contains(&s.qualified)
                && !old.index.contains_key(&s.qualified)
        })
        .collect()
}

/// The last path segment of a written type with its generic arguments dropped, so `std::fmt::Debug`
/// and `core::fmt::Debug` both give `Debug`.
pub(crate) fn last_segment(path: &str) -> &str {
    let base = path.split('<').next().unwrap_or(path);
    base.rsplit("::").next().unwrap_or(base).trim()
}

/// A path written with a crate name other than std, core or alloc.
pub(crate) fn is_crate_path(path: &str) -> bool {
    path.contains("::")
        && !path.starts_with("std::")
        && !path.starts_with("core::")
        && !path.starts_with("alloc::")
}

/// The last path segment of each text, so that names match across crates.
pub(crate) fn last_segments<'a>(texts: &[&'a str]) -> HashSet<&'a str> {
    texts.iter().map(|t| last_segment(t)).collect()
}

/// Builds the hit for a located symbol, naming the symbol and the lint detail.
pub(crate) fn hit(located: &Symbol, symbol: &str, detail: String) -> Hit {
    Hit {
        symbol: symbol.to_string(),
        detail,
        file: located.file.clone(),
        line: located.line,
    }
}
