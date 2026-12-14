//! PARAMETER_REQUIRED_CHANGED: an optional parameter becomes required.

use super::prelude::*;

/// Catches an optional parameter that becomes required.
/// Old: `def f(a=None)`; new: `def f(a)`.
/// Callers that relied on the default fail with a `TypeError`.
/// Exceptions: a parameter that was already required, and a required parameter that stays
/// required.
pub struct ParameterRequiredChanged;

impl Compare for ParameterRequiredChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_CHANGED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ParameterMadeRequired],
        message: "parameter {detail} of {symbol} became required",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(Code::ParameterMadeRequired, ParamChange::became_required)
    }
}
