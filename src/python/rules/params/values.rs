//! The parameter rules for requiredness, defaults and annotations, and for added required
//! parameters.

use super::check::check_pairs;
use super::detail::{added_required, changed_default, changed_required, changed_type};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

parameter_rule!(
    /// Catches an optional parameter that becomes required.
    /// Old: `def f(a=None)`; new: `def f(a)`.
    /// Callers that relied on the default fail with a `TypeError`.
    /// Exceptions: a parameter that was already required, and a required parameter that stays
    /// required.
    ParameterChangedRequired,
    "PARAMETER_CHANGED_REQUIRED",
    "parameter {detail} of {symbol} became required",
    changed_required
);

parameter_rule!(
    /// Catches a changed default value of an optional parameter.
    /// Old: `def f(a=1)`; new: `def f(a=2)`.
    /// Callers that relied on the old default get different results without any error.
    /// Exceptions: variadic parameters, and parameters that are required on either side.
    ParameterChangedDefault,
    "PARAMETER_CHANGED_DEFAULT",
    "default of parameter {detail} of {symbol} changed",
    changed_default
);

parameter_rule!(
    /// Catches a new required parameter whose name did not exist in the old function.
    /// Old: `def f(a)`; new: `def f(a, b)`.
    /// Every existing call that omits `b` fails with a `TypeError`.
    /// Exceptions: a new parameter with a default, and a required parameter whose name existed
    /// before.
    ParameterAddedRequired,
    "PARAMETER_ADDED_REQUIRED",
    "required parameter {detail} was added to {symbol}",
    added_required
);

parameter_rule!(
    /// Catches a parameter annotation that changes to a different type text on both sides.
    /// Old: `def f(a: int)`; new: `def f(a: str)`.
    /// Type checkers reject callers that pass the old type.
    /// Exceptions: widening to `| None` or `Optional[...]`, which keeps every value the old
    /// annotation accepted, and an annotation present on one side only.
    ParameterChangedType,
    "PARAMETER_CHANGED_TYPE",
    "parameter of {symbol} changed type: {detail}",
    changed_type
);
