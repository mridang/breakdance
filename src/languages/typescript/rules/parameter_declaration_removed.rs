//! PARAMETER_DECLARATION_REMOVED: a parameter position the old signature had is gone.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PARAMETER_DECLARATION_REMOVED: a parameter position the old signature had is gone.
///
/// Example: old `greet(name: string, loud: boolean)`, new `greet(name: string)`.
/// Why: a call that passes the dropped argument stops compiling.
/// Exceptions: a position that is still present under the same index, even if renamed.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "{symbol} parameter {detail} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .flat_map(|p| p.removed_parameters())
            .collect::<Hits>()
            .findings(self))
    }
}
