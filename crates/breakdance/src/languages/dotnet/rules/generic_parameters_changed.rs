//! The breakage rule for a symbol whose type parameters change count or order.

use super::facts::ABSENT;
use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Flags a symbol whose type parameters change in number or order. A pure rename is not
/// reported.
///
/// Old: `public class Box<T>`. New: `public class Box<T, U>`.
///
/// Why it breaks users: an added or removed type parameter changes how the type is written, and a
/// reordered one changes the meaning of explicit type arguments. A rename alone is harmless to
/// callers, so it is not reported.
///
/// Exceptions: symbols whose type parameters keep their count and order, including a rename.
/// The constraint rules report changed bounds.
pub struct GenericParametersChanged;

/// Whether the type parameters changed shape: their number, or a name that moved to another
/// position. A name that only changed, in place, is a pure
/// rename, which no caller can see.
fn reshaped(pair: SymbolPair<'_>) -> bool {
    let (old, new) = (
        pair.old.shape().type_params(),
        pair.new.shape().type_params(),
    );
    if old.len() != new.len() {
        return true;
    }
    old.iter().enumerate().any(|(index, a)| {
        new.iter()
            .position(|b| b.name() == a.name())
            .is_some_and(|at| at != index)
    })
}

impl Compare for GenericParametersChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "GENERIC_PARAMETERS_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::TypeGenericsChanged],
        message: "{kind} {symbol} changed its type parameters",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .api_pairs()
            .into_iter()
            .filter(|pair| reshaped(*pair))
            .map(|pair| {
                let describe = |symbol: &Symbol| {
                    let names = symbol
                        .shape()
                        .type_params()
                        .iter()
                        .map(|param| param.name())
                        .collect::<Vec<_>>()
                        .join(", ");
                    if names.is_empty() {
                        ABSENT.to_string()
                    } else {
                        names
                    }
                };
                Hit::at(pair.new).change(describe(pair.old), describe(pair.new))
            })
            .collect()
    }
}
