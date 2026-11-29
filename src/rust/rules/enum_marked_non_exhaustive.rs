//! The `ENUM_MARKED_NON_EXHAUSTIVE` rule: the Rust breakage check for `enum_marked_non_exhaustive`.

use super::*;

/// cargo enum_marked_non_exhaustive: `#[non_exhaustive]` was added to a public enum.
pub(crate) fn enum_marked_non_exhaustive(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["enum"])
        .into_iter()
        .filter(|(o, n)| !o.is_non_exhaustive() && n.is_non_exhaustive())
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
