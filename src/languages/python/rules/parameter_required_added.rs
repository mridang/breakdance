//! PARAMETER_REQUIRED_ADDED: a new required parameter is added to a function.

use super::facts::{Comparison, ParameterChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a new required parameter whose name did not exist in the old function.
/// Old: `def f(a)`; new: `def f(a, b)`.
/// Every existing call that omits `b` fails with a `TypeError`.
/// Exceptions: a new parameter with a default, and a required parameter whose name existed
/// before.
pub struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "required parameter {detail} was added to {symbol}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.parameter_findings(
            conn,
            self,
            ParameterChange::added_required,
        )
    }
}
