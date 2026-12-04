//! Rules for type changes: changed types, alias-to-defined changes and changed result types.

use super::hit::{Hit, hit, public_pairs, written};
use super::side::Side;
use super::symbol::Symbol;

pub(crate) fn type_changed(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| {
            o.source_kind == n.source_kind
                && !o.callable
                && !n.callable
                && (o.type_text != n.type_text || alias_became_defined(o, n))
        })
        .map(|(o, n)| {
            let detail = if alias_became_defined(o, n) {
                format!(
                    "alias of {} -> defined type {}",
                    written(&o.type_text),
                    written(&n.type_text)
                )
            } else {
                format!("{} -> {}", written(&o.type_text), written(&n.type_text))
            };
            hit(n, n, detail)
        })
        .collect()
}

pub(crate) fn alias_became_defined(old: &Symbol, new: &Symbol) -> bool {
    old.alias && !new.alias
}

pub(crate) fn return_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    public_pairs(old, new)
        .into_iter()
        .filter_map(|(o, n)| {
            let before = o.returns.as_ref()?;
            let detail = match n.returns.as_deref() {
                Some(after) if after != before => format!("{before} -> {after}"),
                None => format!("{before} -> (none)"),
                Some(_) => return None,
            };
            Some(hit(n, n, detail))
        })
        .collect()
}
