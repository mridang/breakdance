//! The breakage rule for a property that loses the setter callers used.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a property whose public or protected setter is removed or made private.
///
/// Old: `public string Name { get; set; }`. New: `public string Name { get; }`.
///
/// Why it breaks users: assignments such as `client.Name = "x"` no longer compile.
///
/// Exceptions: a setter that was already non-API (private or internal), and a property that
/// keeps an API setter.
pub struct PropertySetterRemoved;

impl Rule for PropertySetterRemoved {
    fn id(&self) -> &'static str {
        "PROPERTY_SETTER_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} lost its setter"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.lost_setter())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
