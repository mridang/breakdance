//! The PHP rule PARAMETER_DECLARATION_REMOVED: A callable no longer declares a parameter the old
//! one had, matched by position past the new list.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A callable no longer declares a parameter the old one had, matched by position past the new
/// list.
///
/// Example: `run($a, $b)` becomes `run($a)`.
///
/// Breaks users who pass the removed argument, which now fails or is ignored.
///
/// Exceptions: private callables are not compared.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Removed
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "parameter of {symbol} removed: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.parameter_removed()))
    }
}
