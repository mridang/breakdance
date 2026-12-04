//! Breakage rule `ENUM_EXHAUSTIVE_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A new public enum without `non_exhaustive`. Reported for review.
///
/// Example: `pub enum Mode { Fast, Slow }` is added.
///
/// Why review: adding a variant later breaks every exhaustive match downstream.
///
/// Exceptions: enums marked `non_exhaustive`.
pub struct EnumExhaustiveAdded;

impl Rule for EnumExhaustiveAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "ENUM_EXHAUSTIVE_ADDED"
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
        "public enum {symbol} was added without non_exhaustive"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .added(&["enum"])
            .into_iter()
            .filter(|s| !s.is_non_exhaustive())
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
