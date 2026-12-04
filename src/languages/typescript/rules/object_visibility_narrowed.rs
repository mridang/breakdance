//! OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private.
///
/// Example: old `  greet(name: string): string` in a class, new `  private greet(name: string):
/// string`.
/// Why: callers outside the class that used the member stop compiling.
/// Exceptions: a member that stays public, and a member that is public only through an ancestor
/// that is not public on both sides.
pub struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    fn id(&self) -> &'static str {
        "OBJECT_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Narrowed
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} narrowed from {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .paired()
            .into_iter()
            .filter(|p| !p.new.is_public())
            .map(|p| {
                let detail = format!("public -> {}", p.new.row.source_visibility);
                p.new.hit(detail)
            })
            .collect::<Hits>()
            .findings(self))
    }
}
