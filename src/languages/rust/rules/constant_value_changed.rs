//! Breakage rule `CONSTANT_VALUE_CHANGED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public constant's value changed. Reported for review.
///
/// Example: `pub const MAX: u32 = 10;` becomes `pub const MAX: u32 = 20;`.
///
/// Why review: constants are inlined into downstream builds, so array sizes and match arms
/// that use the value can change silently.
///
/// Exceptions: constants without a recorded value on either side.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Value
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public {symbol} changed value: {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["constant"])
            .into_iter()
            .filter_map(|p| p.value_transition().map(|t| p.hit(t.describe())));
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
