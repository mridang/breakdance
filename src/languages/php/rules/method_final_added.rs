//! The PHP rule METHOD_FINAL_ADDED: A method gains the `final` modifier.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A method gains the `final` modifier.
///
/// Example: `public function run()` becomes `final public function run()`.
///
/// Breaks users whose subclasses override the method, since the override no longer compiles.
///
/// Exceptions: none.
pub struct MethodFinalAdded;

impl Rule for MethodFinalAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "METHOD_FINAL_ADDED"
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
        "method {symbol} became {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| {
            c.gained_modifier(SymbolKind::Method, Modifier::Final)
        }))
    }
}
