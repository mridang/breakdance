//! METHOD_ABSTRACT_ADDED: a method gains `abstract`.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// METHOD_ABSTRACT_ADDED: a method gains `abstract`.
///
/// Example: old `run(): void { }`, new `abstract run(): void;`.
/// Why: subclasses that do not implement the method stop compiling.
/// Exceptions: a method that was already abstract, and functions that are not methods.
pub struct MethodAbstractAdded;

impl Rule for MethodAbstractAdded {
    fn id(&self) -> &'static str {
        "METHOD_ABSTRACT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{symbol} became abstract"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .filter(|p| {
                p.new.row.kind == Some(SymbolKind::Method)
                    && p.new.is_abstract
                    && !p.old.is_abstract
            })
            .map(|p| p.new.hit(""))
            .collect::<Hits>()
            .findings(self))
    }
}
