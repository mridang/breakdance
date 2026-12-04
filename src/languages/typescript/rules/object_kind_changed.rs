//! OBJECT_KIND_CHANGED: the same path changes group, for example a class becomes an interface.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// OBJECT_KIND_CHANGED: the same path changes group, for example a class becomes an interface.
///
/// Example: old `export class Client {}`, new `export interface Client {}`.
/// Why: `new Client()` and `value.method` stop compiling when the name changes what it is.
/// Exceptions: a change between two kinds in the same group, such as a method and a function.
pub struct ObjectKindChanged;

impl Rule for ObjectKindChanged {
    fn id(&self) -> &'static str {
        "OBJECT_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Kind
    }

    fn message(&self) -> &'static str {
        "{symbol} changed from {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| p.kind_changed())
            .map(|p| p.new.hit(p.transition()))
            .collect::<Hits>()
            .findings(self))
    }
}
