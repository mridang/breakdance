//! The `EXHAUSTIVE_STRUCT_ADDED` rule: the Rust breakage check for `exhaustive_struct_added`.

use super::*;

/// cargo exhaustive_struct_added: a new public struct with no private fields and no non_exhaustive.
pub(crate) fn exhaustive_struct_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["struct"])
        .into_iter()
        .filter(|s| !s.is_non_exhaustive() && !s.has_stripped_fields())
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}
