//! PARAMETER_KIND_CHANGED: a parameter changes its kind in one of Griffe's incompatible directions.

use super::prelude::*;

/// Catches a parameter whose kind changes in one of Griffe's incompatible directions, such as
/// positional-only to keyword-only.
/// Old: `def f(a, /)`; new: `def f(*, a)`.
/// Positional calls that worked before stop binding the parameter.
/// Exceptions: changes in the other directions, and unchanged variadic parameters.
pub struct ParameterKindChanged;

impl Compare for ParameterKindChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_KIND_CHANGED",
        severity: Severity::Breaking,
        category: Category::Signature,
        codes: &[Code::ParameterPassingChanged],
        message: "parameter {detail} of {symbol} changed kind",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(Code::ParameterPassingChanged, ParamChange::kind_changed)
    }
}
