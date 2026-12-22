//! The widening rule: a parameter of a public callable accepts more than it did.

use super::prelude::*;
use types::{Renames, Shift};

/// PARAMETER_TYPE_WIDENED catches a parameter whose type now accepts every value the old one did:
/// `Int` became `Int?`, `any Shape` became a generic `S: Shape`, `[Int]` became `some
/// Sequence<Int>`.
///
/// Old: `func add(_ value: Int)`. New: `func add(_ value: Int?)`. Every call that compiled still
/// compiles.
///
/// It is a review finding, not a break: callers are unaffected, but a type that overrides or
/// implements the callable must now match the new type, and a reference to the function changes
/// its type. Exceptions: a type that only changed under renamed generic parameters is not
/// reported, and neither is a parameter that dropped `@escaping`.
pub struct ParameterTypeWidened;

impl Compare for ParameterTypeWidened {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_WIDENED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::ParameterTypeChanged],
        message: "public {symbol} parameter {name} now accepts {to}, which includes {from}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.param_hits(|param| {
            let renames = Renames::of(change, param.symbol);
            let widened = param.old.type_differs_from(param.new)
                && types::shift_of(&renames, param) == Some(Shift::Widened);
            widened.then(|| {
                param
                    .hit()
                    .parameter(param.new.name())
                    .change(param.old.written_type(), param.new.written_type())
                    .with("from", param.old.written_type())
                    .with("to", param.new.written_type())
            })
        })
    }
}
