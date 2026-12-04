//! Breakage rule `RETURN_TYPE_CHANGED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public function or method changed its declared return type.
///
/// Example: `fn len(&self) -> usize` becomes `fn len(&self) -> u64`.
///
/// Why it breaks: callers that use the old result type no longer compile.
///
/// Exceptions: functions that record no return type on either side.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Type
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public {symbol} changed result type: {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["function", "method"])
            .into_iter()
            .filter_map(|p| p.return_transition().map(|t| p.hit(t.describe())));
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
