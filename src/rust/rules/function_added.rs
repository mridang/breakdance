//! The `FUNCTION_ADDED` rule: the Rust breakage check for `function_added`.

use super::*;

/// cargo function_added: a new public free function, its parent the package root.
pub(crate) fn function_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["function"])
        .into_iter()
        .filter(|s| {
            s.parent
                .as_deref()
                .and_then(|p| new.get(p))
                .is_some_and(|p| p.source_kind == "package")
        })
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}
