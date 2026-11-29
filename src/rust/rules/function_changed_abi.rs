//! The `FUNCTION_CHANGED_ABI` rule: the Rust breakage check for `function_changed_abi`.

use super::*;

/// cargo function_changed_abi: the extern ABI modifier was removed, or one was added.
pub(crate) fn function_changed_abi(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        for word in o.modifiers.iter().filter(|w| w.starts_with("extern")) {
            if !n.has(word) {
                hits.push(hit(n, &n.qualified, word.clone()));
            }
        }
        for word in n.modifiers.iter().filter(|w| w.starts_with("extern")) {
            if !o.has(word) {
                hits.push(hit(n, &n.qualified, word.clone()));
            }
        }
    }
    hits
}
