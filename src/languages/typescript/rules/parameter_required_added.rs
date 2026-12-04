//! PARAMETER_REQUIRED_ADDED: a new required parameter at a position the old one did not have.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_REQUIRED_ADDED: a new required parameter at a position the old one did not have.
///
/// Example: old `greet(name: string)`, new `greet(name: string, loud: boolean)`.
/// Why: every existing call that omits the new argument stops compiling.
/// Exceptions: optional parameters, rest parameters, and positions the old signature had.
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
        "{symbol} gained required parameter {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .flat_map(|p| p.added_required_parameters())
            .collect::<Hits>()
            .findings(self))
    }
}
