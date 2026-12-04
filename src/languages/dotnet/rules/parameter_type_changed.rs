//! The review rule for a parameter whose type changes.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Flags a parameter, matched by name, whose type text changes.
///
/// Old: `void Send(string to)`. New: `void Send(Address to)`.
///
/// Why it needs review: a widened type can be harmless while a narrowed or unrelated type breaks
/// every caller, and the rule cannot tell which.
///
/// Exceptions: parameters whose type text is the same on both sides, and parameters that are not
/// present on both sides.
pub struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed the type of parameter {param} from {old} to {new}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.retyped_parameters())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
