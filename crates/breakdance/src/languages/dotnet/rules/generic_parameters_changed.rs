//! The breakage rule for a symbol whose type parameters change count, order or constraints.

use super::facts::ABSENT;
use super::facts::api::Api;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::taxonomy::Code;

/// Flags a symbol whose type parameters change in number, order or bounds. A pure rename is not
/// reported.
///
/// Old: `public class Box<T>`. New: `public class Box<T, U>`.
///
/// Why it breaks users: an added or removed type parameter changes how the type is written, and a
/// reordered one changes the meaning of explicit type arguments. A rename alone is harmless to
/// callers, so it is not reported.
///
/// Exceptions: symbols whose type parameters keep their count, order and bounds, including a
/// rename of a parameter with the same bounds.
pub struct GenericParametersChanged;

/// Whether the type parameters changed shape: their number, a bound at a position, or a name that
/// moved to another position. A name that only changed, in place, with the same bounds is a pure
/// rename, which no caller can see.
fn reshaped(pair: SymbolPair<'_>) -> bool {
    let (old, new) = (
        pair.old.shape().type_params(),
        pair.new.shape().type_params(),
    );
    if old.len() != new.len() {
        return true;
    }
    let bounds_changed = old.iter().zip(new).any(|(a, b)| a.bounds() != b.bounds());
    let moved = old.iter().enumerate().any(|(index, a)| {
        new.iter()
            .position(|b| b.name() == a.name())
            .is_some_and(|at| at != index)
    });
    bounds_changed || moved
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
                let names = |symbol: &Symbol| {
                    let names = symbol.shape().type_param_names();
                    if names.is_empty() {
                        ABSENT.to_string()
                    } else {
                        names.join(", ")
                    }
                };
                Hit::at(pair.new).change(names(pair.old), names(pair.new))
            })
            .collect()
    }
}
