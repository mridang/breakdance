//! PARAMETER_TYPE_CHANGED: a parameter annotation changes to a different type text on both sides.

use super::facts::{Comparison, ParameterChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter annotation that changes to a different type text on both sides.
/// Old: `def f(a: int)`; new: `def f(a: str)`.
/// Type checkers reject callers that pass the old type.
/// Exceptions: widening to `| None` or `Optional[...]`, which keeps every value the old
/// annotation accepted, and an annotation present on one side only.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "parameter of {symbol} changed type: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.parameter_findings(conn, self, ParameterChange::type_changed)
    }
}
