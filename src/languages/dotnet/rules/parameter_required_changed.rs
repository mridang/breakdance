//! The breakage rule for an optional parameter that becomes required.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an optional parameter that becomes required on the new side.
///
/// Old: `void Connect(string host, int port = 80)`. New: `void Connect(string host, int port)`.
///
/// Why it breaks users: calls that relied on the default value no longer compile.
///
/// Exceptions: a parameter that was already required, and one that is new (see
/// `PARAMETER_REQUIRED_ADDED`).
pub struct ParameterRequiredChanged;

impl Rule for ParameterRequiredChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} made the parameter {param} required"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.made_required())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
