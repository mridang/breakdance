//! The PHP rule PROPERTY_READONLY_ADDED: A property gains the `readonly` modifier.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A property gains the `readonly` modifier.
///
/// Example: `public int $id;` becomes `public readonly int $id;`.
///
/// Breaks users who assign the property after construction, since the assignment now fails.
///
/// Exceptions: none.
pub struct PropertyReadonlyAdded;

impl Rule for PropertyReadonlyAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PROPERTY_READONLY_ADDED"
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
        "property {symbol} became {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| {
            c.gained_modifier(SymbolKind::Property, Modifier::Readonly)
        }))
    }
}
