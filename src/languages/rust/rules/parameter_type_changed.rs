//! Breakage rule `PARAMETER_TYPE_CHANGED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A parameter at the same position of a public function or method changed its written type.
///
/// Example: `fn scale(x: f64)` becomes `fn scale(x: f32)`.
///
/// Why it breaks: callers that pass the old type no longer compile.
///
/// Exceptions: changes where either snapshot records no written type.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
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
        "public {symbol} changed parameter {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                p.retyped_parameters()
                    .into_iter()
                    .map(move |t| p.hit(t.describe()))
            });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
