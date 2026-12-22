//! Whether a change of a symbol's type parameters leaves the written uses of the old symbol working.
//! A bound dropped, a default added, a parameter renamed in place and a defaulted parameter added at
//! the end all leave them working. A bound added, a default removed or changed, a reorder and a
//! required parameter added do not.

use super::equivalence::{elision_applies, type_names};
use crate::ir::rules::core::symbol::Symbol;
use std::collections::BTreeSet;

/// Whether every written use of the old type parameters still names the same parameters in the new
/// ones: the same positions, bounds no stricter, defaults kept or added, and any new parameter
/// defaulted. A lifetime parameter may come or go when elision gives the same lifetimes.
pub(crate) fn loosened(old: &Symbol, new: &Symbol) -> bool {
    if lifetimes(old) != lifetimes(new) && !(elision_applies(old) && elision_applies(new)) {
        return false;
    }
    loosened_types(old, new)
}

/// Whether a callable that is not an item of a trait only dropped lifetime parameters that its
/// written parameters, result and bounds no longer name, and kept every type parameter loosely.
/// Nobody writes an explicit lifetime argument for such a lifetime, so every call still compiles.
pub(crate) fn lifetimes_dropped(old: &Symbol, new: &Symbol) -> bool {
    let (before, after) = (lifetimes(old), lifetimes(new));
    let dropped: Vec<&&str> = before.iter().filter(|name| !after.contains(name)).collect();
    if dropped.is_empty() || after.iter().any(|name| !before.contains(name)) {
        return false;
    }
    let named = |symbol: &Symbol| {
        let params = symbol.params().iter().map(|p| p.written_type().to_string());
        let bounds = symbol
            .shape()
            .type_params()
            .iter()
            .flat_map(|p| p.bounds().iter().cloned());
        params
            .chain(symbol.returns().map(String::from))
            .chain(bounds)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let text = named(new);
    let used = |name: &str| {
        text.match_indices(name).any(|(at, _)| {
            !text[at + name.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
        })
    };
    matches!(new.source_kind(), "function" | "method")
        && !dropped.iter().any(|name| used(name))
        && loosened_types(old, new)
}

/// Whether the type and const parameters, leaving lifetimes aside, are no stricter.
fn loosened_types(old: &Symbol, new: &Symbol) -> bool {
    let (before, after) = (generics(old), generics(new));
    let (old_names, new_names) = (type_names(old), type_names(new));
    if after.len() < before.len() {
        return false;
    }
    let reordered = old_names.iter().enumerate().any(|(at, name)| {
        new_names
            .iter()
            .enumerate()
            .any(|(to, n)| to != at && n == name)
    });
    if reordered {
        return false;
    }
    let shared = before.iter().zip(&after).all(|(old, new)| {
        let bounded = new
            .bounds
            .iter()
            .filter(|b| !b.starts_with('?'))
            .all(|b| old.bounds.contains(b))
            && old
                .bounds
                .iter()
                .filter(|b| b.starts_with('?'))
                .all(|b| new.bounds.contains(b));
        let defaults = match (&old.default, &new.default) {
            (None, _) => true,
            (Some(a), Some(b)) => a == b,
            (Some(_), None) => false,
        };
        bounded && defaults && old.constant == new.constant
    });
    shared && after[before.len()..].iter().all(|p| p.default.is_some())
}

/// Whether the new symbol replaces `impl Trait` arguments of the old one with type parameters that
/// have the same bounds and that some parameter uses. Callers never named the `impl` argument, and
/// inference finds the named one, so the change adds nothing they must write.
pub(crate) fn added_for_impl_args(old: &Symbol, new: &Symbol) -> bool {
    let (old_names, new_names) = (type_names(old), type_names(new));
    if new_names.len() <= old_names.len() || new_names[..old_names.len()] != old_names[..] {
        return false;
    }
    let impl_bounds: Vec<Vec<String>> = old
        .params()
        .iter()
        .filter_map(|p| p.written_type().strip_prefix("impl "))
        .map(sorted_bounds)
        .collect();
    let generics = generics(new);
    new_names[old_names.len()..].iter().all(|name| {
        let Some(param) = generics.iter().find(|g| g.name == *name) else {
            return false;
        };
        param.default.is_none()
            && impl_bounds.contains(&sorted(&param.bounds))
            && new.params().iter().any(|p| p.written_type() == *name)
    })
}

/// A type parameter as the comparison reads it: its name, its bounds, its default and whether it is
/// a const parameter.
struct Generic {
    name: String,
    bounds: Vec<String>,
    default: Option<String>,
    constant: bool,
}

/// The type and const parameters of a symbol that are not lifetimes, in position order.
fn generics(symbol: &Symbol) -> Vec<Generic> {
    let constants = const_names(symbol);
    symbol
        .shape()
        .type_params()
        .iter()
        .filter(|p| !p.name().starts_with('\''))
        .map(|p| Generic {
            name: p.name().to_string(),
            bounds: p.bounds().to_vec(),
            default: p.default().map(String::from),
            constant: constants.contains(p.name()),
        })
        .collect()
}

/// The lifetime parameters of a symbol, each with its quote.
fn lifetimes(symbol: &Symbol) -> Vec<&str> {
    symbol
        .shape()
        .type_params()
        .iter()
        .map(|p| p.name())
        .filter(|name| name.starts_with('\''))
        .collect()
}

/// The names of the const parameters of a symbol.
pub(crate) fn const_names(symbol: &Symbol) -> BTreeSet<String> {
    symbol
        .shape()
        .attribute("ext.const_params")
        .and_then(|text| {
            serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(text).ok()
        })
        .map(|map| map.keys().cloned().collect())
        .unwrap_or_default()
}

/// The bounds of a type as a sorted list, split on `+`.
fn sorted_bounds(text: &str) -> Vec<String> {
    let bounds: Vec<String> = text.split(" + ").map(|b| b.trim().to_string()).collect();
    sorted(&bounds)
}

/// The list in sorted order.
fn sorted(bounds: &[String]) -> Vec<String> {
    let set: BTreeSet<String> = bounds.iter().cloned().collect();
    set.into_iter().collect()
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "type_params.test.rs"]
mod tests;
