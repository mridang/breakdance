//! The breakage rule for a parameter whose written default value changes.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter whose written default value changes.
///
/// Old: `void Retry(int times = 3)`. New: `void Retry(int times = 5)`.
///
/// Why it breaks users: calls that omit the argument now run with a different value, which is
/// silent behaviour change rather than a compile error.
///
/// Exceptions: a parameter that gains or loses its default (see `PARAMETER_REQUIRED_CHANGED`),
/// and parameters whose default text is the same on both sides.
pub struct ParameterDefaultChanged;

impl Rule for ParameterDefaultChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_DEFAULT_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Value
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed the default of parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.changed_defaults())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
