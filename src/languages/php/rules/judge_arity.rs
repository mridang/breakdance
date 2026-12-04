//! The judges of parameter arity: a new required parameter, an optional parameter that became
//! required, and a parameter that changed between variadic and positional.

use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::predicates::*;
use crate::languages::php::rules::sym::*;

/// Each parameter the new callable adds past the old parameter list that is neither optional nor
/// variadic.
pub(crate) fn parameter_added_required(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
        return vec![];
    };
    ns.params
        .iter()
        .enumerate()
        .filter(|(i, p)| *i >= os.params.len() && !p.optional && !p.variadic)
        .map(|(_, p)| hit(qualified, p.name.clone()))
        .collect()
}

/// Each old optional parameter that the new callable requires.
pub(crate) fn parameter_became_required(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
        return vec![];
    };
    os.params
        .iter()
        .zip(&ns.params)
        .filter(|(op, np)| op.optional && !op.variadic && !np.optional && !np.variadic)
        .map(|(_, np)| hit(qualified, np.name.clone()))
        .collect()
}

/// Each parameter that changed between variadic and positional, matched by name.
pub(crate) fn parameter_kind_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if !is_callable(o) || !not_private(o) {
        return vec![];
    }
    let (Some(os), Some(ns)) = (&o.signature, &n.signature) else {
        return vec![];
    };
    let word = |variadic: bool| if variadic { "variadic" } else { "positional" };
    os.params
        .iter()
        .filter_map(|op| {
            let np = ns.params.iter().find(|np| np.name == op.name)?;
            (op.variadic != np.variadic).then(|| {
                hit(
                    qualified,
                    format!(
                        "{}: {} -> {}",
                        op.name,
                        word(op.variadic),
                        word(np.variadic)
                    ),
                )
            })
        })
        .collect()
}
