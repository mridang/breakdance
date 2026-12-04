//! The judges of constant and property values: a changed constant value, a changed property
//! default and a changed property type.

use crate::ir::vocab::{SymbolKind, Visibility};
use crate::languages::php::rules::attr::*;
use crate::languages::php::rules::helpers::*;
use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::sym::*;

/// A public or protected constant whose value the new snapshot changed, shown as `old -> new`.
pub(crate) fn constant_value_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if o.kind != Some(SymbolKind::Constant)
        || n.kind != Some(SymbolKind::Constant)
        || o.visibility == Some(Visibility::Private)
    {
        return vec![];
    }
    match (attr(o), attr(n)) {
        (Some((_, ov)), Some((_, nv))) if ov != nv => {
            vec![hit(qualified, format!("{ov} -> {nv}"))]
        }
        _ => vec![],
    }
}

/// A property whose default value changed, where a missing default reads as `null`.
pub(crate) fn property_default_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
        return vec![];
    }
    match (attr(o), attr(n)) {
        (Some((_, ov)), Some((_, nv))) => {
            let ov = if ov.is_empty() {
                "null".to_string()
            } else {
                ov
            };
            let nv = if nv.is_empty() {
                "null".to_string()
            } else {
                nv
            };
            if ov != nv {
                vec![hit(qualified, format!("{ov} -> {nv}"))]
            } else {
                vec![]
            }
        }
        _ => vec![],
    }
}

/// A property whose native type changed, shown with each type as a short label.
pub(crate) fn property_type_changed(qualified: &str, o: &Sym, n: &Sym) -> Vec<Hit> {
    if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
        return vec![];
    }
    match (attr(o), attr(n)) {
        (Some((ot, _)), Some((nt, _))) if ot != nt => vec![hit(
            qualified,
            format!("{} -> {}", type_label(&ot), type_label(&nt)),
        )],
        _ => vec![],
    }
}
