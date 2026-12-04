//! The PHP rule CONSTANT_FINAL_ADDED: A class constant gains the `final` modifier.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A class constant gains the `final` modifier.
///
/// Example: `const LIMIT = 10;` becomes `final public const LIMIT = 10;`.
///
/// Breaks users whose subclasses override the constant, since the override no longer compiles.
///
/// Exceptions: none.
pub struct ConstantFinalAdded;

impl Rule for ConstantFinalAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "CONSTANT_FINAL_ADDED"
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
        "constant {symbol} became {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| {
            c.gained_modifier(SymbolKind::Constant, Modifier::Final)
        }))
    }
}
