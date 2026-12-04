//! PARAMETER_REQUIRED_CHANGED: an optional parameter becomes required.

use super::facts::{Comparison, ParameterChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an optional parameter that becomes required.
/// Old: `def f(a=None)`; new: `def f(a)`.
/// Callers that relied on the default fail with a `TypeError`.
/// Exceptions: a parameter that was already required, and a required parameter that stays
/// required.
pub struct ParameterRequiredChanged;

impl Rule for ParameterRequiredChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "parameter {detail} of {symbol} became required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.parameter_findings(
            conn,
            self,
            ParameterChange::became_required,
        )
    }
}
