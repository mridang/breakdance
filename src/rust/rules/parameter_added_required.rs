//! The `PARAMETER_ADDED_REQUIRED` rule: the Rust breakage check for `parameter_added_required`.

use super::*;

/// A public function or method that gained a parameter, which is always required in Rust.
pub(crate) fn parameter_added_required(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        let before = params_text(old, &o.qualified);
        for (name, _) in params_text(new, &n.qualified).iter().skip(before.len()) {
            hits.push(hit(n, &n.qualified, name.clone()));
        }
    }
    hits
}
