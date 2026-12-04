//! The `ENUM_VARIANT_MARKED_DEPRECATED` rule: the Rust breakage check for
//! `enum_variant_marked_deprecated`.

use super::*;

/// cargo enum_variant_marked_deprecated: an enum variant was newly deprecated.
pub(crate) fn enum_variant_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["enum_case"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
