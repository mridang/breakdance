//! PARAMETER_REQUIRED_CHANGED: an optional parameter at a position became required.

use super::prelude::*;

/// PARAMETER_REQUIRED_CHANGED: an optional parameter at a position became required.
///
/// Example: old `greet(name: string, loud?: boolean)`, new `greet(name: string, loud: boolean)`.
/// Why: calls that omit the argument stop compiling.
/// Exceptions: a parameter that stays optional, and one that was already required.
pub struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterMadeRequired],
        message: "{symbol} parameter {detail} became required",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            let params = pair.same_position_params().into_iter();
            params
                .filter(|(old, new)| old.is_optional() && !new.is_optional())
                .map(move |(_, new)| pair.new.hit(new.name()).parameter(new.name()))
        })
    }
}
