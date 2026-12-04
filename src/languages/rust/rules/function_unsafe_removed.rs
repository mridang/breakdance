//! Breakage rule `FUNCTION_UNSAFE_REMOVED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public function or method stopped being `unsafe`. Reported for review.
///
/// Example: `pub unsafe fn read()` becomes `pub fn read()`.
///
/// Why review: `unsafe` blocks around its calls become unnecessary, and the function may need
/// its safety documentation revised.
///
/// Exceptions: functions still unsafe in the new snapshot.
pub struct FunctionUnsafeRemoved;

impl Rule for FunctionUnsafeRemoved {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "FUNCTION_UNSAFE_REMOVED"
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
        "public function {symbol} is no longer unsafe"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["function", "method"])
            .into_iter()
            .filter(|p| p.lost_modifier("unsafe"))
            .map(|p| p.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
