//! PARAMETER_TYPE_CHANGED: a parameter annotation changes to a different type text on both sides.

use super::prelude::*;

/// Catches a parameter annotation that changes to a different type text on both sides.
/// Old: `def f(a: int)`; new: `def f(a: str)`.
/// Type checkers reject callers that pass the old type.
/// Exceptions: widening to `| None` or `Optional[...]`, which keeps every value the old
/// annotation accepted, and an annotation present on one side only.
pub struct ParameterTypeChanged;

impl Compare for ParameterTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        message: "parameter of {symbol} changed type: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(ParamChange::type_changed)
    }
}
