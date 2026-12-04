//! The `ENUM_NO_LONGER_NON_EXHAUSTIVE` rule: the Rust breakage check for
//! `enum_no_longer_non_exhaustive`.

use super::*;

/// cargo enum_no_longer_non_exhaustive: `#[non_exhaustive]` was removed from an enum.
pub(crate) fn enum_no_longer_non_exhaustive(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["enum"])
        .into_iter()
        .filter(|(o, n)| o.is_non_exhaustive() && !n.is_non_exhaustive())
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
