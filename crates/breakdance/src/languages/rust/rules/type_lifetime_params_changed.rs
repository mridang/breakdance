//! Breakage rule `TYPE_LIFETIME_PARAMS_CHANGED`.

use super::facts::Transition;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;

/// The number of lifetime parameters a type declares. Lifetimes are named with a leading quote, so
/// their count is read from the names alone.
fn lifetimes(symbol: &Symbol) -> usize {
    symbol
        .shape()
        .type_params()
        .iter()
        .filter(|p| p.name().starts_with('\''))
        .count()
}

/// A public struct, enum, union or trait declares a different number of lifetime parameters.
///
/// Example: `pub struct Example<'a, 'b>` becomes `pub struct Example<'a, 'b, 'c>`, or
/// `pub struct Name<'a>` becomes `pub struct Name`.
///
/// Why it breaks: every written use of the type must give the same number of lifetime arguments,
/// so uses that name the old count no longer compile. Renaming a lifetime keeps its count and is
/// not reported.
///
/// Exceptions: changes to type parameters that are not lifetimes, which need the default of each
/// parameter to decide and are not read here.
pub struct TypeLifetimeParamsChanged;

impl Compare for TypeLifetimeParamsChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "TYPE_LIFETIME_PARAMS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeGenericsChanged],
        message: "public {symbol} changed its lifetime parameters: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .pairs(&["struct", "enum", "union", "trait"])
            .into_iter()
            .filter_map(|p| {
                let before = lifetimes(p.old).to_string();
                let after = lifetimes(p.new).to_string();
                Transition::between(None, Some(&before), Some(&after))
                    .map(|t| Hit::about(p.new, t.describe()).change(t.before(), t.after()))
            })
            .collect()
    }
}
