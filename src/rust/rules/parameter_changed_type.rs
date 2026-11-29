//! The `PARAMETER_CHANGED_TYPE` rule: the Rust breakage check for `parameter_changed_type`.

use super::*;

/// A public function or method whose parameter at the same position changed its written type.
pub(crate) fn parameter_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        let after = params_text(new, &n.qualified);
        for ((name, from), (_, to)) in params_text(old, &o.qualified).iter().zip(after) {
            if let (Some(from), Some(to)) = (from, to) {
                if from != to {
                    hits.push(hit(n, &n.qualified, format!("{name} from {from} to {to}")));
                }
            }
        }
    }
    hits
}
