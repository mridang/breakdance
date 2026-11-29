//! The `UNION_ADDED` rule: the Rust breakage check for `union_added`.

use super::*;

/// cargo union_added: a new public union.
pub(crate) fn union_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["union"])
        .into_iter()
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}
