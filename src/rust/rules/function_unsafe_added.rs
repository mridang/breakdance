//! The `FUNCTION_UNSAFE_ADDED` rule: the Rust breakage check for `function_unsafe_added`.

use super::*;

/// cargo function_unsafe_added: a public function or method became unsafe.
pub(crate) fn function_unsafe_added(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["function", "method"])
        .into_iter()
        .filter(|(o, n)| !o.has("unsafe") && n.has("unsafe"))
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
