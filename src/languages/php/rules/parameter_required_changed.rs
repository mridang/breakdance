//! The PHP rule PARAMETER_REQUIRED_CHANGED: A parameter that had a default value is required in the
//! new callable.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A parameter that had a default value is required in the new callable.
///
/// Example: `run($a = 1)` becomes `run($a)`.
///
/// Breaks callers that relied on omitting the argument.
///
/// Exceptions: variadic parameters are not compared.
pub struct ParameterRequiredChanged;

impl Rule for ParameterRequiredChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_CHANGED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "parameter of {symbol} became required: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.parameter_required_changed()))
    }
}
