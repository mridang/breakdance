//! Breakage rule `STRUCT_OPAQUE_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A new public struct with private fields and no `non_exhaustive`. Reported for review.
///
/// Example: `pub struct Handle { inner: u8 }` is added.
///
/// Why review: the struct is opaque today, but a maintainer may later expose a field, so a person
/// should confirm it is intended without `non_exhaustive`.
///
/// Exceptions: structs marked `non_exhaustive`.
pub struct StructOpaqueAdded;

impl Rule for StructOpaqueAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "STRUCT_OPAQUE_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public struct {symbol} was added with private fields and without non_exhaustive"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .added(&["struct"])
            .into_iter()
            .filter(|s| !s.is_non_exhaustive() && s.has_stripped_fields())
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
