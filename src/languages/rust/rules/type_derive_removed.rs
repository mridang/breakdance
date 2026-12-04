//! Breakage rule `TYPE_DERIVE_REMOVED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public struct, enum or union stopped implementing a std trait that `#[derive]` writes.
///
/// Example: `#[derive(Clone)]` is removed from `pub struct Point`.
///
/// Why it breaks: callers that clone or compare the value stop compiling.
///
/// Exceptions: derivable traits the new snapshot still implements. This is a proxy: the adapter
/// reads only the `implements` relation.
pub struct TypeDeriveRemoved;

impl Rule for TypeDeriveRemoved {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TYPE_DERIVE_REMOVED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Removed
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public type {symbol} no longer implements derived trait {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["struct", "enum", "union"])
            .into_iter()
            .flat_map(|p| {
                p.removed_relations("implements")
                    .into_iter()
                    .filter(|t| t.is_derivable())
                    .map(move |t| p.hit(t.text()))
            });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
