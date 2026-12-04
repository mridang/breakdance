//! The breakage rule for a new required parameter that an existing overload gains.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a new required parameter that the old overload did not have.
///
/// Old: `void Send(string to)`. New: `void Send(string to, int retries)`.
///
/// Why it breaks users: every existing call `Send(to)` now fails to compile.
///
/// Exceptions: optional parameters (with a default value), and parameters of a member that was not
/// API on the old side.
pub struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} gained the required parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.added_required())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
