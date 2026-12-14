//! PARAMETER_REQUIRED_ADDED: a new required parameter at a position the old one did not have.

use super::prelude::*;

/// PARAMETER_REQUIRED_ADDED: a new required parameter at a position the old one did not have.
///
/// Example: old `greet(name: string)`, new `greet(name: string, loud: boolean)`.
/// Why: every existing call that omits the new argument stops compiling.
/// Exceptions: optional parameters, rest parameters, and positions the old signature had.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "{symbol} gained required parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let added = pair.added_params().into_iter();
            added
                .filter(|param| param.is_required())
                .map(move |param| pair.new.hit(param.name()).parameter(param.name()))
        })
    }
}
