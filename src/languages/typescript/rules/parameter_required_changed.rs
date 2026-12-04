//! PARAMETER_REQUIRED_CHANGED: an optional parameter at a position became required.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_REQUIRED_CHANGED: an optional parameter at a position became required.
///
/// Example: old `greet(name: string, loud?: boolean)`, new `greet(name: string, loud: boolean)`.
/// Why: calls that omit the argument stop compiling.
/// Exceptions: a parameter that stays optional, and one that was already required.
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
        "{symbol} parameter {detail} became required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .flat_map(|p| p.made_required_parameters())
            .collect::<Hits>()
            .findings(self))
    }
}
