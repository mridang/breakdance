//! The PHP rule PARAMETER_REFERENCE_CHANGED: A parameter switches between by-value and by-
//! reference, matched by position.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A parameter switches between by-value and by-reference, matched by position.
///
/// Example: `run(array $a)` becomes `run(array &$a)`.
///
/// Breaks callers that pass a value the callee now modifies in place, or that rely on the callee
/// not writing to it.
///
/// Exceptions: private callables are not compared.
pub struct ParameterReferenceChanged;

impl Rule for ParameterReferenceChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PARAMETER_REFERENCE_CHANGED"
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
        "parameter of {symbol} changed by-reference: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.parameter_reference_changed()))
    }
}
