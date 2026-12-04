//! The breakage rule for a parameter that starts or stops being passed by reference.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter that starts or stops being passed by reference (`ref`, `out`).
///
/// Old: `bool TryParse(string s, int value)`. New: `bool TryParse(string s, ref int value)`.
///
/// Why it breaks users: the call site must now pass the argument by reference, so existing calls
/// no longer compile.
///
/// Exceptions: a parameter whose passing mode is the same on both sides.
pub struct ParameterReferenceChanged;

impl Rule for ParameterReferenceChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_REFERENCE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed how it passes parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.changed_passing())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
