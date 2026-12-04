//! The review rule for a parameter that a new overload no longer has.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Flags a parameter, matched by name, that the new overload no longer has.
///
/// Old: `void Send(string to, int retries)`. New: `void Send(string to)`.
///
/// Why it needs review: callers that pass the argument stop compiling, but a removed parameter
/// that was unused may be a safe cleanup.
///
/// Exceptions: a parameter that is still present under the same name on the new side.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} removed parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.removed_parameters())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
