//! PARAMETER_ORDER_CHANGED: a positional parameter of a function moved to another index, so the
//! same positional call binds a different value.

use super::facts::{Comparison, ParameterChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a positional parameter whose position changed, so the same positional call binds a
/// different value.
/// Old: `def f(a, b)`; new: `def f(b, a)`.
/// Positional calls pass their arguments to the wrong parameters without raising an error.
/// Exceptions: a positional parameter that keeps its index is not reported.
pub struct ParameterOrderChanged;

impl Rule for ParameterOrderChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_ORDER_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Signature
    }

    fn message(&self) -> &'static str {
        "parameter {detail} of {symbol} moved"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.parameter_findings(conn, self, ParameterChange::moved)
    }
}
