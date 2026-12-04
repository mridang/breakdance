//! The `ENUM_VARIANT_ADDED` rule: the Rust breakage check for `enum_variant_added`.

use super::*;

/// cargo enum_variant_added: a variant was added to a public enum that is exhaustive on both sides.
pub(crate) fn enum_variant_added(old: &Side, new: &Side) -> Vec<Hit> {
    members_of_pairs(old, new, &["enum"])
        .into_iter()
        .filter(|(o, n, _)| !o.is_non_exhaustive() && !n.is_non_exhaustive())
        .filter(|(o, _, _)| !o.has_stripped_variants())
        .filter(|(_, _, m)| m.source_kind == "enum_case" && !old.index.contains_key(&m.qualified))
        .map(|(_, n, m)| hit(m, &n.qualified, m.name.clone()))
        .collect()
}
