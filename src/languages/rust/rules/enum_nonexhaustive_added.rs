//! Breakage rule `ENUM_NONEXHAUSTIVE_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// `#[non_exhaustive]` was added to a public enum.
///
/// Example: `pub enum Kind` gains `#[non_exhaustive]`.
///
/// Why it breaks: exhaustive matches in downstream code stop compiling without a wildcard arm.
///
/// Exceptions: enums that were already non_exhaustive.
pub struct EnumNonexhaustiveAdded;

impl Rule for EnumNonexhaustiveAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "ENUM_NONEXHAUSTIVE_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public enum {symbol} was marked non_exhaustive"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["enum"])
            .into_iter()
            .filter(|p| !p.old.is_non_exhaustive() && p.new.is_non_exhaustive())
            .map(|p| p.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
