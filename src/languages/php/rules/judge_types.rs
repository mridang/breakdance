//! The judges of types: a changed parameter type, a changed return by-reference flag and a changed
//! return type. A widened parameter (one that gains `null`) and a narrowed return are not breaking.

use crate::languages::php::rules::helpers::*;
use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::predicates::*;
use crate::languages::php::rules::sym::*;

/// Each parameter whose type changed to something other than the old type or the old type with
/// `null` added. A parameter with no type, or `mixed`, accepts every old value, so it is not a
/// change.
pub(crate) fn parameter_type_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
        return vec![];
    };
    let mut hits = Vec::new();
    for (op, np) in os.params.iter().zip(&ns.params) {
        let nt = np.ty.clone().unwrap_or_default();
        if nt.is_empty() || nt == "mixed" {
            continue;
        }
        let ot = op.ty.clone().unwrap_or_default();
        if ot != nt && nt != format!("{ot}|null") {
            hits.push(hit(
                qualified,
                format!("{}: {} -> {}", op.name, type_label(&ot), nt),
            ));
        }
    }
    hits
}

/// A callable that changed from returning by reference to by value, or the reverse.
pub(crate) fn return_by_reference_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
        return vec![];
    };
    match (os.returns_by_ref, ns.returns_by_ref) {
        (true, false) => vec![hit(qualified, "by-reference -> by-value")],
        (false, true) => vec![hit(qualified, "by-value -> by-reference")],
        _ => vec![],
    }
}

/// A callable whose declared return type changed, or was dropped. A return type that gains `null`
/// is not breaking.
pub(crate) fn return_type_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let Some(ot) = o.signature.as_ref().and_then(|s| s.returns.clone()) else {
        return vec![];
    };
    match n.signature.as_ref().and_then(|s| s.returns.clone()) {
        None => vec![hit(qualified, format!("{ot} -> no type"))],
        Some(nt) if ot != nt && ot != format!("{nt}|null") => {
            vec![hit(qualified, format!("{ot} -> {nt}"))]
        }
        Some(_) => vec![],
    }
}
