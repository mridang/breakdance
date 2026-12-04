//! The `CONSTANT_VALUE_CHANGED` rule: the Rust breakage check for `constant_value_changed`.

use super::*;

/// A public constant whose value changed.
pub(crate) fn constant_value_changed(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["constant"])
        .into_iter()
        .filter_map(|(o, n)| match (&o.value, &n.value) {
            (Some(from), Some(to)) if from != to => {
                Some(hit(n, &n.qualified, format!("from {from} to {to}")))
            }
            _ => None,
        })
        .collect()
}
