//! The `PARAMETER_REMOVED` rule: the Rust breakage check for `parameter_removed`.

use super::*;

/// A public function or method that the new snapshot drops parameters from the end of.
pub(crate) fn parameter_removed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        let after = params_text(new, &n.qualified);
        for (name, _) in params_text(old, &o.qualified).iter().skip(after.len()) {
            hits.push(hit(n, &n.qualified, name.clone()));
        }
    }
    hits
}
