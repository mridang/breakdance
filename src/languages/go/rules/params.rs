//! Rules for parameters: changed types, removed parameters and added required parameters.

use super::hit::{Hit, hit, public_pairs, written};
use super::side::Side;
use super::symbol::{Param, Symbol};

pub(crate) fn parameter_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in public_pairs(old, new) {
        if !matches!(o.source_kind.as_str(), "function" | "method") {
            continue;
        }
        for param in &o.params {
            let Some(counterpart) = n.params.iter().find(|p| p.position == param.position) else {
                continue;
            };
            if param.type_text != counterpart.type_text {
                let detail = format!(
                    "{}: {} -> {}",
                    param.name,
                    written(&param.type_text),
                    written(&counterpart.type_text)
                );
                hits.push(hit(n, n, detail));
            }
        }
    }
    hits
}

pub(crate) fn is_callable(symbol: &Symbol) -> bool {
    matches!(symbol.source_kind.as_str(), "function" | "method")
}

pub(crate) fn written_params(params: &[Param]) -> String {
    params
        .iter()
        .map(|p| format!("{}: {}", p.name, written(&p.type_text)))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn parameter_removed(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| is_callable(n) && n.params.len() < o.params.len())
        .map(|(o, n)| hit(n, n, written_params(&o.params[n.params.len()..])))
        .collect()
}

pub(crate) fn parameter_added_required(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| is_callable(n) && n.params.len() > o.params.len())
        .map(|(o, n)| hit(n, n, written_params(&n.params[o.params.len()..])))
        .collect()
}
