//! The `TRAIT_MARKED_DEPRECATED` rule: the Rust breakage check for `trait_marked_deprecated`.

use super::*;

/// cargo trait_marked_deprecated: a trait was newly deprecated.
pub(crate) fn trait_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["trait"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
