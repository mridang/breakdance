//! The review rule for a method whose return type changes.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Flags a method whose return type changes.
///
/// Old: `public int Count()`. New: `public long Count()`.
///
/// Why it needs review: callers that assign the result to the old type stop compiling, while
/// callers that only pass it on may be unaffected.
///
/// Exceptions: symbols whose signature is the same on both sides, and a symbol that gains a
/// signature, which is not a return change.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed return type from {old} to {new}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.returns_changed())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
