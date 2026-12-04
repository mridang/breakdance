//! Breakage rule `FUNCTION_DECLARATION_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A new public free function at the package root. Reported for review.
///
/// Example: `pub fn parse()` is added to the crate root.
///
/// Why review: a new name can collide with a glob import in a downstream crate.
///
/// Exceptions: functions inside modules, which are not package-root functions.
pub struct FunctionDeclarationAdded;

impl Rule for FunctionDeclarationAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "FUNCTION_DECLARATION_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public function {symbol} was added"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let new = change.new();
        let hits = change
            .added(&["function"])
            .into_iter()
            .filter(|s| {
                s.parent()
                    .and_then(|parent| new.symbol(parent))
                    .is_some_and(|parent| parent.kind() == "package")
            })
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
