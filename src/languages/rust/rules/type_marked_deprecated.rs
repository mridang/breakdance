//! The `TYPE_MARKED_DEPRECATED` rule: the Rust breakage check for `type_marked_deprecated`.

use super::*;

/// cargo type_marked_deprecated: a struct, enum, union or type alias was newly deprecated.
pub(crate) fn type_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["struct", "enum", "union", "type_alias"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
