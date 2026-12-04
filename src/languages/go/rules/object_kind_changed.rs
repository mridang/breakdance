//! The OBJECT_KIND_CHANGED rule: a public Go symbol changed what kind of declaration it is.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public symbol that both snapshots declare now has a different source kind.
///
/// It catches a public symbol whose source kind, such as `function`, `struct` or `interface`, is
/// different in the new snapshot from the old one.
///
/// Example: `Shape` was a `struct` and is now an `interface`. The rule reports
/// `public Shape changed kind: struct -> interface`.
///
/// It breaks users because code that builds or uses the old kind of declaration no longer
/// compiles against the new one.
///
/// Exceptions: a symbol that keeps its source kind is not reported, and a symbol that is not
/// public in both snapshots is ignored.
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
        "public {symbol} changed kind: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.source_kind_changed())
            .map(|pair| Hit::about(pair.new, pair.kind_transition()));
        Ok(hits.map(|hit| hit.into_finding(self)).collect())
    }
}
