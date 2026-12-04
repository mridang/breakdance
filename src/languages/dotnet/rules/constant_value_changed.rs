//! The breakage rule for a `const` field whose written value changes.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a `const` field whose written value changes.
///
/// Old: `public const int Version = 1;`. New: `public const int Version = 2;`.
///
/// Why it breaks users: `const` values are copied into the callers at compile time, so callers
/// built against the old value keep using it until they are rebuilt.
///
/// Exceptions: constants whose value text is the same on both sides, and constants where one side
/// carries no value.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Value
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed its constant value"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.value_changed())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
