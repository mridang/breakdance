//! Breakage rule `OBJECT_KIND_CHANGED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public struct, enum, union or trait changed to another of those kinds.
///
/// Example: `pub struct Repr` becomes `pub enum Repr`.
///
/// Why it breaks: every use of the old kind, such as constructors, patterns and impls, breaks.
///
/// Exceptions: symbols that are not public on both sides, and kinds outside the four above.
pub struct ObjectKindChanged;

impl Rule for ObjectKindChanged {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "OBJECT_KIND_CHANGED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Kind
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public type {symbol} changed kind to {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        const TYPE_KINDS: [&str; 4] = ["struct", "enum", "union", "trait"];
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|p| p.kind_changed_within(&TYPE_KINDS))
            .map(|p| p.hit(p.new.kind()));
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
