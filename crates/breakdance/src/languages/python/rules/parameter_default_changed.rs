//! PARAMETER_DEFAULT_CHANGED: the default value of an optional parameter changes.

use super::prelude::*;

/// Catches a changed default value of an optional parameter.
/// Old: `def f(a=1)`; new: `def f(a=2)`.
/// Callers that relied on the old default get different results without any error.
/// Exceptions: variadic parameters, and parameters that are required on either side.
pub struct ParameterDefaultChanged;

impl Compare for ParameterDefaultChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_DEFAULT_CHANGED",
        severity: Severity::Breaking,
        category: Category::Value,
        codes: &[Code::DefaultChanged],
        message: "default of parameter {detail} of {symbol} changed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(Code::DefaultChanged, ParamChange::default_changed)
    }
}
