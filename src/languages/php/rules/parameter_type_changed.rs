//! The PHP rule PARAMETER_TYPE_CHANGED: A parameter's type changes to something other than the old
//! type or the old type with `null` added.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A parameter's type changes to something other than the old type or the old type with `null`
/// added.
///
/// Example: `run(int $a)` becomes `run(string $a)`.
///
/// Breaks callers that pass values of the old type, which now fail at runtime.
///
/// Exceptions: adding `|null` widens the type and is not reported; no type or `mixed` accepts every
/// value.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Type
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "parameter of {symbol} changed type: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.parameter_type_changed()))
    }
}
