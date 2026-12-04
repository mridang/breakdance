//! Breakage rule `ENUM_NONEXHAUSTIVE_REMOVED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// `#[non_exhaustive]` was removed from a public enum. Reported for review.
///
/// Example: `#[non_exhaustive]` is removed from `pub enum Kind`.
///
/// Why review: downstream wildcard arms may become unreachable, and new variants can now break
/// exhaustive matches.
///
/// Exceptions: enums still marked non_exhaustive in the new snapshot.
pub struct EnumNonexhaustiveRemoved;

impl Rule for EnumNonexhaustiveRemoved {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "ENUM_NONEXHAUSTIVE_REMOVED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public enum {symbol} is no longer non_exhaustive"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["enum"])
            .into_iter()
            .filter(|p| p.old.is_non_exhaustive() && !p.new.is_non_exhaustive())
            .map(|p| p.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
