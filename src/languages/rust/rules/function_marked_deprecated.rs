//! The `FUNCTION_MARKED_DEPRECATED` rule: the Rust breakage check for `function_marked_deprecated`.

use super::*;

/// cargo function_marked_deprecated: a free function was newly deprecated.
pub(crate) fn function_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["function"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
