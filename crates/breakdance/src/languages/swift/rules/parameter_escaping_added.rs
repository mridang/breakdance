//! The escaping rule: a closure parameter of a public callable becomes `@escaping`.

use super::prelude::*;
use types::{Renames, Shift};

/// PARAMETER_ESCAPING_ADDED catches a closure parameter that gains `@escaping`.
///
/// Old: `func run(_ work: () -> Void)`. New: `func run(_ work: @escaping () -> Void)`. A call that
/// passes a closure literal still compiles, and so does a call that passes a stored closure.
///
/// It is a review finding, not a break: a caller that forwards its own non-escaping closure
/// parameter no longer compiles, which only that code can tell. Exceptions: a parameter that drops
/// `@escaping` is compatible and is not reported.
pub struct ParameterEscapingAdded;

impl Compare for ParameterEscapingAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_ESCAPING_ADDED",
        severity: Severity::Review,
        category: Category::Type,
        codes: &[Code::ParameterPassingChanged],
        message: "public {symbol} parameter {name} is now escaping",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.param_hits(|param| {
            let renames = Renames::of(change, param.symbol);
            let added = param.old.type_differs_from(param.new)
                && types::shift_of(&renames, param) == Some(Shift::EscapingAdded);
            added.then(|| {
                param
                    .hit()
                    .parameter(param.new.name())
                    .change("non-escaping", "@escaping")
            })
        })
    }
}
