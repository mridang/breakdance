//! The PHP rule CLASS_ABSTRACT_ADDED: A class gains the `abstract` modifier.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A class gains the `abstract` modifier.
///
/// Example: `class Repo {}` becomes `abstract class Repo {}`.
///
/// Breaks users because `new Repo()` no longer compiles.
///
/// Exceptions: only classes present in both snapshots are compared.
pub struct ClassAbstractAdded;

impl Rule for ClassAbstractAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "CLASS_ABSTRACT_ADDED"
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
            c.gained_modifier(SymbolKind::Class, Modifier::Abstract)
        }))
    }
}
