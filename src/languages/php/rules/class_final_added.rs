//! The PHP rule CLASS_FINAL_ADDED: A class gains the `final` modifier.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A class gains the `final` modifier.
///
/// Example: `class Repo {}` becomes `final class Repo {}`.
///
/// Breaks users because any subclass of `Repo` no longer compiles.
///
/// Exceptions: only classes present in both snapshots are compared.
pub struct ClassFinalAdded;

impl Rule for ClassFinalAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "CLASS_FINAL_ADDED"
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
        "class {symbol} became {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| {
            c.gained_modifier(SymbolKind::Class, Modifier::Final)
        }))
    }
}
