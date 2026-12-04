//! The `TYPE_KIND_CHANGED` rule: the Rust breakage check for `type_kind_changed`.

use super::*;

/// A public type whose kind changed between struct, enum, union and trait.
pub(crate) fn type_kind_changed(old: &Side, new: &Side) -> Vec<Hit> {
    const TYPES: &[&str] = &["struct", "enum", "union", "trait"];
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| {
            o.source_kind != n.source_kind
                && TYPES.contains(&o.source_kind.as_str())
                && TYPES.contains(&n.source_kind.as_str())
        })
        .map(|(_, n)| hit(n, &n.qualified, n.source_kind.clone()))
        .collect()
}
