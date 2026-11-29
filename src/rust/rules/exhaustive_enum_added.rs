//! The `EXHAUSTIVE_ENUM_ADDED` rule: the Rust breakage check for `exhaustive_enum_added`.

use super::*;

/// cargo exhaustive_enum_added: a new public enum without non_exhaustive.
pub(crate) fn exhaustive_enum_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["enum"])
        .into_iter()
        .filter(|s| !s.is_non_exhaustive())
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}
