//! Breakage rule `FUNCTION_DEPRECATION_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A free function was newly marked `#[deprecated]`. Reported for review.
///
/// Example: `#[deprecated]` is added to `pub fn old()`.
///
/// Why review: callers get warnings and must migrate.
///
/// Exceptions: functions that were already deprecated.
pub struct FunctionDeprecationAdded;

impl Rule for FunctionDeprecationAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "FUNCTION_DEPRECATION_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Deprecated
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public function {symbol} was marked deprecated"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .newly_deprecated(&["function"])
            .into_iter()
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
