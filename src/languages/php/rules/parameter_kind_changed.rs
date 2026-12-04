//! The PHP rule PARAMETER_KIND_CHANGED: A parameter of the same name switches between variadic and
//! positional.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A parameter of the same name switches between variadic and positional.
///
/// Example: `run(...$items)` becomes `run($items)`.
///
/// Breaks callers that pass several arguments, or that pass an array to the parameter.
///
/// Exceptions: parameters are matched by name, so a renamed parameter is not compared.
pub struct ParameterKindChanged;

impl Rule for ParameterKindChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PARAMETER_KIND_CHANGED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Signature
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "parameter of {symbol} changed kind: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.parameter_kind_changed()))
    }
}
