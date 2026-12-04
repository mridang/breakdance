//! Breakage rule `UNION_DECLARATION_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A new public union. Reported for review.
///
/// Example: `pub union Bits { a: u32, b: f32 }` is added.
///
/// Why review: it is new public surface that downstream code may collide with, and reading its
/// fields is unsafe.
///
/// Exceptions: unions that are not public on both sides.
pub struct UnionDeclarationAdded;

impl Rule for UnionDeclarationAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "UNION_DECLARATION_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public union {symbol} was added"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change.added(&["union"]).into_iter().map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
