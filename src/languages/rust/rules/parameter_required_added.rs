//! Breakage rule `PARAMETER_REQUIRED_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public function or method gained a parameter. Every Rust parameter is required.
///
/// Example: `fn scale(x: f64)` becomes `fn scale(x: f64, factor: f64)`.
///
/// Why it breaks: every existing call omits the new argument and stops compiling.
///
/// Exceptions: symbols that are not public on both sides, and parameters already present.
pub struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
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
        "public {symbol} gained required parameter {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                p.added_parameters()
                    .into_iter()
                    .map(move |param| p.hit(param.name()))
            });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
