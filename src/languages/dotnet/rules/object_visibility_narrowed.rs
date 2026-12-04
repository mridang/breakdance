//! The breakage rule for a public or protected member that becomes less visible.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected member whose visibility drops on the new side.
///
/// Old: `public void Fetch()`. New: `internal void Fetch()`.
///
/// Why it breaks users: callers outside the assembly can no longer reach the member.
///
/// Exceptions: members that were not API on the old side, such as internal or hidden ones.
pub struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    fn id(&self) -> &'static str {
        "OBJECT_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Narrowed
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} was narrowed to {visibility}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.narrowed_visibility())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
