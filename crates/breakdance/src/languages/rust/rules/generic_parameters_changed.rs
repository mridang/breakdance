//! Breakage rule `GENERIC_PARAMETERS_CHANGED`.

use super::facts::Transition;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use std::collections::{BTreeMap, BTreeSet};

/// The type and const parameters of one symbol, in position order, with lifetimes left out.
///
/// A lifetime is named with a leading quote; TYPE_LIFETIME_PARAMS_CHANGED judges those.
pub struct Generics {
    /// Each parameter as its name, the type of a const parameter, and whether it has no default.
    params: Vec<(String, Option<String>, bool)>,
}

impl Generics {
    /// The type and const parameters of a symbol, read from its declaration.
    pub fn of(symbol: &Symbol) -> Self {
        let consts: BTreeMap<String, String> = symbol
            .shape()
            .attribute("ext.const_params")
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        let params = symbol
            .shape()
            .type_params()
            .iter()
            .filter(|p| !p.name().starts_with('\''))
            .map(|p| {
                let constant = consts.get(p.name()).cloned();
                (p.name().to_string(), constant, p.default().is_none())
            })
            .collect();
        Self { params }
    }

    /// The number of parameters that have no default.
    pub fn required(&self) -> usize {
        self.params
            .iter()
            .filter(|(_, _, required)| *required)
            .count()
    }

    /// The parameters as written, in position order, such as `T, const N: usize`.
    pub fn written(&self) -> String {
        self.params
            .iter()
            .map(|(name, constant, _)| match constant {
                Some(ty) => format!("const {name}: {ty}"),
                None => name.clone(),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The names in position order.
    fn names(&self) -> Vec<&str> {
        self.params
            .iter()
            .map(|(name, _, _)| name.as_str())
            .collect()
    }

    /// Whether the position of the parameter at `at` is a const parameter.
    fn is_const(&self, at: usize) -> bool {
        self.params[at].1.is_some()
    }

    /// Whether a use of the old parameters breaks against the new ones: a required parameter is
    /// added, a parameter is removed, a position changes kind, a const parameter changes its type,
    /// or the same names come back in another order. A rename, or a defaulted parameter added at
    /// the end, does not break.
    pub fn breaks(old: &Self, new: &Self) -> bool {
        let shared = old.params.len();
        let head = new.params.get(..shared).unwrap_or(&new.params);
        let reordered = {
            let heads: BTreeSet<&str> = head.iter().map(|(n, _, _)| n.as_str()).collect();
            let olds: BTreeSet<&str> = old.names().into_iter().collect();
            heads == olds && old.names() != new.names()[..head.len()]
        };
        new.required() > old.required()
            || new.params.len() < old.params.len()
            || (0..head.len()).any(|at| old.is_const(at) != new.is_const(at))
            || head.iter().zip(&old.params).any(
                |(n, o)| matches!((&o.1, &n.1), (Some(before), Some(after)) if before != after),
            )
            || reordered
    }
}

/// One side of a change as a fact: the text, or `(none)` when the side declares no parameters.
fn side(text: &str) -> &str {
    if text.is_empty() { "(none)" } else { text }
}

/// A public struct, enum, union or trait whose type or const parameters change in a way that
/// breaks uses of the type.
///
/// Example: `pub trait Store<T>` becomes `pub trait Store<T, U>`, or `pub struct Pair<A, B = u8>`
/// becomes `pub struct Pair<A, B>`, or `pub struct Pair<A, B>` becomes `pub struct Pair<B, A>`.
///
/// Why it breaks: every written use of the type or trait must give the same parameters in the same
/// order. A `impl Store<u8> for S` no longer compiles once a second parameter is required, a
/// `Pair<u8, i64>` that names the old positions means something else after a reorder, and a
/// `Buf<5usize>` no longer compiles once `const N: usize` becomes `const N: u8`.
///
/// Exceptions: a rename at the same position, a defaulted parameter added after the others, a
/// default added to an existing parameter, and lifetime parameters, which
/// TYPE_LIFETIME_PARAMS_CHANGED reports.
pub struct GenericParametersChanged;

impl Compare for GenericParametersChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "GENERIC_PARAMETERS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeGenericsChanged],
        message: "public {symbol} changed its type parameters: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union", "trait"])
            .into_iter()
            .filter_map(|p| {
                let (old, new) = (Generics::of(p.old), Generics::of(p.new));
                if !Generics::breaks(&old, &new) {
                    return None;
                }
                let (before, after) = (old.written(), new.written());
                Transition::between(None, Some(&before), Some(&after)).map(|t| {
                    Hit::about(p.new, t.describe()).change(side(t.before()), side(t.after()))
                })
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "generic_parameters_changed.test.rs"]
mod tests;
