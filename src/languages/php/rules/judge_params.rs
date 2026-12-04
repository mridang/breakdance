//! The judges of parameters that keep their place: a by-reference change and a parameter the new
//! callable no longer has. Each applies to callables that are reachable from outside their class.

use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::predicates::*;
use crate::languages::php::rules::sym::*;

/// A parameter that changed between by-reference and by-value, one hit per parameter.
pub(crate) fn parameter_by_reference_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
        return vec![];
    };
    let mut hits = Vec::new();
    for (op, np) in os.params.iter().zip(&ns.params) {
        if op.by_ref && !np.by_ref {
            hits.push(hit(
                qualified,
                format!("{}: by-reference -> by-value", op.name),
            ));
        } else if !op.by_ref && np.by_ref {
            hits.push(hit(
                qualified,
                format!("{}: by-value -> by-reference", op.name),
            ));
        }
    }
    hits
}

/// Each parameter the old callable had that the new one no longer has.
pub(crate) fn parameter_removed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
        return vec![];
    };
    os.params
        .iter()
        .skip(ns.params.len())
        .map(|p| hit(qualified, p.name.clone()))
        .collect()
}
