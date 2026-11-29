//! The `RETURN_CHANGED_TYPE` rule: the Rust breakage check for `return_changed_type`.

use super::*;

/// A public function or method whose declared return type changed.
pub(crate) fn return_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["function", "method"])
        .into_iter()
        .filter_map(|(o, n)| {
            let from = old.returns.get(&o.qualified)?;
            let to = new.returns.get(&n.qualified)?;
            (from != to).then(|| hit(n, &n.qualified, format!("from {from} to {to}")))
        })
        .collect()
}
