//! OBJECT_DECLARATION_REMOVED: a public member at a path the old snapshot had is gone from the new
//! one.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// OBJECT_DECLARATION_REMOVED: a public member at a path the old snapshot had is gone from the new
/// one.
///
/// Example: old `export function greet(name: string): string`, new has nothing at `greet`.
/// Why: every import and call of the removed name stops compiling.
/// Exceptions: members under a non-public ancestor, and members whose container is not a
/// container on both sides; a changed signature at the same path is not a removal.
pub struct ObjectDeclarationRemoved;

impl Rule for ObjectDeclarationRemoved {
    fn id(&self) -> &'static str {
        "OBJECT_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .old()
            .public_members(change.new())
            .into_iter()
            .filter(|m| !change.new().has_path(&m.path))
            .map(|m| m.hit(""))
            .collect::<Hits>()
            .findings(self))
    }
}
