//! PARAMETER_ORDER_CHANGED: a positional parameter of a function moved to another index, so the
//! same positional call binds a different value.

use super::prelude::*;

/// Catches a positional parameter whose position changed, so the same positional call binds a
/// different value.
/// Old: `def f(a, b)`; new: `def f(b, a)`.
/// Positional calls pass their arguments to the wrong parameters without raising an error.
/// Exceptions: a positional parameter that keeps its index is not reported.
pub struct ParameterOrderChanged;

impl Compare for ParameterOrderChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_ORDER_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterMoved],
        message: "parameter {detail} of {symbol} moved",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(Code::ParameterMoved, ParamChange::moved)
    }
}
