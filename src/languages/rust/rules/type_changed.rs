//! The `TYPE_CHANGED` rule: the Rust breakage check for `type_changed`.

use super::*;

/// A public field, constant or static whose written type changed.
pub(crate) fn type_changed(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["field", "constant", "variable"])
        .into_iter()
        .filter_map(|(o, n)| {
            let from = old.types.get(&o.qualified)?;
            let to = new.types.get(&n.qualified)?;
            (from != to).then(|| hit(n, &n.qualified, format!("from {from} to {to}")))
        })
        .collect()
}
