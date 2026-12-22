//! PARAMETER_REQUIRED_ADDED: a new required parameter is added to a function.

use super::prelude::*;

/// Catches a new required parameter whose name did not exist in the old function.
/// Old: `def f(a)`; new: `def f(a, b)`.
/// Every existing call that omits `b` fails with a `TypeError`.
/// Exceptions: a new parameter with a default, a required parameter whose name existed before, and
/// a positional-only parameter that takes the position of a positional-only parameter of the old
/// function.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "required parameter {detail} was added to {symbol}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).param_hits(Code::ParameterAdded, ParamChange::added_required)
    }
}
