//! Breakage rule `OBJECT_VISIBILITY_NARROWED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public item became crate-visible only, from `pub` to `pub(crate)`.
///
/// Example: `pub fn load()` becomes `pub(crate) fn load()`.
///
/// Why it breaks: downstream code can no longer name or call the item.
///
/// Exceptions: items that were not public in the old snapshot.
pub struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "OBJECT_VISIBILITY_NARROWED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Narrowed
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public {symbol} was narrowed to {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .narrowed_to_internal()
            .into_iter()
            .map(|s| s.hit("pub(crate)"));
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
