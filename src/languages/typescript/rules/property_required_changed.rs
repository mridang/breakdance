//! PROPERTY_REQUIRED_CHANGED: an optional interface member becomes required.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PROPERTY_REQUIRED_CHANGED: an optional interface member becomes required.
///
/// Example: old `interface Opts { retries?: number }`, new `interface Opts { retries: number }`.
/// Why: object literals that omit the member, and every implementer, stop compiling.
/// Exceptions: optional members of classes, which the rule does not compare.
pub struct PropertyRequiredChanged;

impl Rule for PropertyRequiredChanged {
    fn id(&self) -> &'static str {
        "PROPERTY_REQUIRED_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{symbol} became required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| {
                p.old.optional && !p.new.optional && change.new().is_interface(p.new.parent_name())
            })
            .map(|p| p.new.hit("optional -> required"))
            .collect::<Hits>()
            .findings(self))
    }
}
