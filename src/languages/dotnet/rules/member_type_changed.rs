//! The review rule for a field or property whose declared type changes.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Flags a field or property whose declared type text changes.
///
/// Old: `public int Count { get; }`. New: `public long Count { get; }`.
///
/// Why it needs review: a widened type can be harmless while a narrowed or unrelated type breaks
/// every caller, and the rule cannot tell which.
///
/// Exceptions: symbols whose type text is the same on both sides.
pub struct MemberTypeChanged;

impl Rule for MemberTypeChanged {
    fn id(&self) -> &'static str {
        "MEMBER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed type from {old} to {new}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.retyped())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
