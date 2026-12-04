//! The PHP rule PARAMETER_REQUIRED_ADDED: A callable gains a required parameter past the old
//! parameter list.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A callable gains a required parameter past the old parameter list.
///
/// Example: `run($a)` becomes `run($a, $b)`.
///
/// Breaks every caller that does not pass the new argument.
///
/// Exceptions: optional and variadic parameters are not required, so they are not reported.
pub struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "required parameter added to {symbol}: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.parameter_required_added()))
    }
}
