//! The RETURN_TYPE_CHANGED rule: a public Go function or method changed its result type.

use super::function_value_type_changed::FunctionValueTypeChanged;
use super::type_params;
use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::compare::Compare;
use crate::ir::rules::core::hit::Hit;
use crate::ir::rules::core::spec::RuleSpec;
use crate::ir::taxonomy::Code;

/// Breaking rule: a public function or method has a different result type, or no longer has one.
///
/// It catches a public symbol with a recorded return type whose return type is different in the
/// new snapshot, or is missing there. A function that gains its first result is reported too, as
/// `(none) -> type`, because its type changes for every caller that stores it.
///
/// Example: `Count() int` became `Count() int64`. The rule reports
/// `public example.com/lib.Count changed result type: int -> int64`.
///
/// It breaks users because callers that store or compare the result no longer type-check.
///
/// Exceptions: a return type that is unchanged is not reported, and neither is one that differs
/// only in the names of the type parameters or only in how the same type is written, nor a
/// receive-only channel result that became bidirectional, which FUNCTION_VALUE_TYPE_CHANGED
/// reviews.
pub struct ReturnTypeChanged;

impl ReturnTypeChanged {
    /// The result a symbol that had none now declares, as the old text `(none)` and the new type.
    fn gained_result(pair: SymbolPair<'_>) -> Option<(&str, &str)> {
        match (pair.old.returns(), pair.new.returns()) {
            (None, Some(after)) => Some(("(none)", after)),
            _ => None,
        }
    }
}

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "public {symbol} changed result type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .public_pairs()
            .into_iter()
            .filter_map(|pair| {
                let (before, after) = pair
                    .return_transition()
                    .filter(|(before, after)| {
                        *after == "(none)"
                            || !FunctionValueTypeChanged::result(change, pair, before, after)
                                && !type_params::same(
                                    (change.base(), pair.old, before),
                                    (change.head(), pair.new, after),
                                )
                    })
                    .or_else(|| Self::gained_result(pair))?;
                Some(Hit::about(pair.new, format!("{before} -> {after}")).change(before, after))
            })
            .collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "return_type_changed.test.rs"]
mod tests;
