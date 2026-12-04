//! Breakage rule `STRUCT_EXHAUSTIVE_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A new public struct with no private fields and no `non_exhaustive`. Reported for review.
///
/// Example: `pub struct Config { pub a: u8 }` is added.
///
/// Why review: downstream code can build it with a literal, so a field added later breaks it.
///
/// Exceptions: structs marked `non_exhaustive`, and structs with stripped fields.
pub struct StructExhaustiveAdded;

impl Rule for StructExhaustiveAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "STRUCT_EXHAUSTIVE_ADDED"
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
        "public struct {symbol} was added without private fields or non_exhaustive"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .added(&["struct"])
            .into_iter()
            .filter(|s| !s.is_non_exhaustive() && !s.has_stripped_fields())
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
