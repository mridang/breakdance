//! RETURN_TYPE_CHANGED: a callable's declared return type text changed.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// RETURN_TYPE_CHANGED: a callable's declared return type text changed.
///
/// Example: old `load(): string`, new `load(): number`.
/// Why: callers that use the result as the old type stop compiling.
/// Exceptions: a narrowing, where the new type is assignable to the old one (for example `"ok"`
/// for `string`), breaks no caller, and a callable that declares no return type on one side.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "{symbol} return type changed: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .callables()
            .into_iter()
            .filter_map(|p| p.changed_return_type())
            .collect::<Hits>()
            .findings(self))
    }
}
