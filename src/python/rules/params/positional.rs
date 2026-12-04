//! The parameter rules for position and kind: removed, moved, and changed kind.

use super::check::check_pairs;
use super::detail::changed_kind;
use super::position::{moved, removed};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

parameter_rule!(
    /// Catches a parameter the old function accepted that the new function no longer has, and that
    /// no `*args` or `**kwargs` in the new signature absorbs.
    /// Old: `def f(a, b)`; new: `def f(a)`.
    /// Callers that pass `b`, by keyword or by position, fail with a `TypeError`.
    /// Exceptions: a removed parameter that a variadic parameter of the new signature swallows.
    ParameterRemoved,
    "PARAMETER_REMOVED",
    "parameter {detail} was removed from {symbol}",
    removed
);

parameter_rule!(
    /// Catches a positional parameter whose position changed, so the same positional call binds a
    /// different value.
    /// Old: `def f(a, b)`; new: `def f(b, a)`.
    /// Positional calls pass their arguments to the wrong parameters without raising an error.
    /// Exceptions: a positional parameter that keeps its index is not reported.
    ParameterMoved,
    "PARAMETER_MOVED",
    "parameter {detail} of {symbol} moved",
    moved
);

parameter_rule!(
    /// Catches a parameter whose kind changes in one of Griffe's incompatible directions, such as
    /// positional-only to keyword-only.
    /// Old: `def f(a, /)`; new: `def f(*, a)`.
    /// Positional calls that worked before stop binding the parameter.
    /// Exceptions: changes in the other directions, and unchanged variadic parameters.
    ParameterChangedKind,
    "PARAMETER_CHANGED_KIND",
    "parameter {detail} of {symbol} changed kind",
    changed_kind
);
