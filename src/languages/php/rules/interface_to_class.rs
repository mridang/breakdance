//! The PHP rule INTERFACE_TO_CLASS: An interface changes kind and becomes a class under the same
//! name.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// An interface changes kind and becomes a class under the same name.
///
/// Example: `interface Repo` is redeclared as `class Repo`.
///
/// Breaks users because `implements Repo` no longer compiles.
///
/// Exceptions: none; the reported kind is the new one.
pub struct InterfaceToClass;

impl Rule for InterfaceToClass {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "INTERFACE_TO_CLASS"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Kind
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "interface {symbol} became a {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| {
            c.changed_kind(SymbolKind::Interface, SymbolKind::Class)
        }))
    }
}
