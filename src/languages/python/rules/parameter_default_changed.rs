//! PARAMETER_DEFAULT_CHANGED: the default value of an optional parameter changes.

use super::facts::{Comparison, ParameterChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a changed default value of an optional parameter.
/// Old: `def f(a=1)`; new: `def f(a=2)`.
/// Callers that relied on the old default get different results without any error.
/// Exceptions: variadic parameters, and parameters that are required on either side.
pub struct ParameterDefaultChanged;

impl Rule for ParameterDefaultChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_DEFAULT_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Value
    }

    fn message(&self) -> &'static str {
        "default of parameter {detail} of {symbol} changed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.parameter_findings(
            conn,
            self,
            ParameterChange::default_changed,
        )
    }
}
