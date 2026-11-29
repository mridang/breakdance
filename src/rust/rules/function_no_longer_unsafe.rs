//! The `FUNCTION_NO_LONGER_UNSAFE` rule: the Rust breakage check for `function_no_longer_unsafe`.

use super::*;

/// cargo function_no_longer_unsafe: a public function or method stopped being unsafe.
pub(crate) fn function_no_longer_unsafe(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["function", "method"])
        .into_iter()
        .filter(|(o, n)| o.has("unsafe") && !n.has("unsafe"))
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}
