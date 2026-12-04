//! Breakage rule `TYPE_COPY_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public struct, enum or union started implementing `Copy`.
///
/// Example: `pub struct Point` gains `impl Copy for Point`.
///
/// Why it breaks: moves of the type become copies, which can change drop behaviour and type
/// inference in downstream code.
///
/// Exceptions: types that already implemented Copy.
pub struct TypeCopyAdded;

impl Rule for TypeCopyAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TYPE_COPY_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public type {symbol} now implements Copy: {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["struct", "enum", "union"])
            .into_iter()
            .flat_map(|p| {
                p.added_relations("implements")
                    .into_iter()
                    .filter(|t| t.name() == "Copy")
                    .map(move |t| p.hit(t.text()))
            });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
