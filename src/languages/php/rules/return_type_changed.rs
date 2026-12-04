//! The PHP rule RETURN_TYPE_CHANGED: A callable's declared return type changes or is dropped.
//! Gaining `|null` narrows nothing and is not reported.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A callable's declared return type changes or is dropped. Gaining `|null` narrows nothing and is
/// not reported.
///
/// Example: `function run(): int` becomes `function run(): string`, or loses its return type.
///
/// Breaks callers that use the returned value as the old type.
///
/// Exceptions: adding `|null` to the return type is not reported.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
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
        "return type of {symbol} changed: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.return_type_changed()))
    }
}
