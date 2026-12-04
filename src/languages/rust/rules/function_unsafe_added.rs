//! Breakage rule `FUNCTION_UNSAFE_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public function or method became `unsafe`.
///
/// Example: `pub fn read()` becomes `pub unsafe fn read()`.
///
/// Why it breaks: every call site must now sit inside an `unsafe` block.
///
/// Exceptions: functions that were already unsafe.
pub struct FunctionUnsafeAdded;

impl Rule for FunctionUnsafeAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "FUNCTION_UNSAFE_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public function {symbol} became unsafe"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["function", "method"])
            .into_iter()
            .filter(|p| p.gained_modifier("unsafe"))
            .map(|p| p.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
