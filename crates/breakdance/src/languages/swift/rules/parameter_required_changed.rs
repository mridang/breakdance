//! The parameter type and default rules: a parameter's type changes, or its default is dropped.

use super::prelude::*;

/// PARAMETER_REQUIRED_CHANGED catches a parameter that had a default and no longer has one.
///
/// Old: `func connect(timeout: Int = 30)`. New: `func connect(timeout: Int)`. Calls that omit
/// `timeout` stop compiling.
///
/// It breaks users because every caller that relied on the default must now pass a value.
/// Exceptions: a parameter that never had a default is not reported, and a new parameter is not
/// matched here.
pub struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterMadeRequired],
        message: "public {symbol} parameter {name} became required",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.param_hits(|param| {
            (param.old.is_optional() && !param.new.is_optional())
                .then(|| param.hit().parameter(param.new.name()))
        })
    }
}
