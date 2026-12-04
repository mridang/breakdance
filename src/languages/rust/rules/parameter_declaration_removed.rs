//! Breakage rule `PARAMETER_DECLARATION_REMOVED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public function or method dropped parameters from the end of its list.
///
/// Example: `fn scale(x: f64, factor: f64)` becomes `fn scale(x: f64)`.
///
/// Why it breaks: every call that passes the removed argument fails to compile.
///
/// Exceptions: symbols that are not public on both sides.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Removed
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public {symbol} lost parameter {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                p.removed_parameters()
                    .into_iter()
                    .map(move |param| p.hit(param.name()))
            });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
