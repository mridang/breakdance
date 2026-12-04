//! The PHP rule CONSTANT_VALUE_CHANGED: A public or protected constant changes its value text,
//! shown as `old -> new`.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A public or protected constant changes its value text, shown as `old -> new`.
///
/// Example: `const LIMIT = 10;` becomes `const LIMIT = 20;`.
///
/// Breaks users who compiled the old value into their code or rely on it in comparisons and loops.
///
/// Exceptions: private constants are not compared.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Value
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "constant {symbol} changed value: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.constant_value_changed()))
    }
}
