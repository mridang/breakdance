//! The breakage rule for a parameter whose kind changes between a value and a variadic form.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter whose kind changes between a value and a variadic (`params`) form.
///
/// Old: `void Log(string message)`. New: `void Log(params string[] messages)`.
///
/// Why it breaks users: the call shape the caller wrote no longer binds to the parameter the
/// same way.
///
/// Exceptions: changes that involve `ref` or `out` passing, which are reported by
/// `PARAMETER_REFERENCE_CHANGED`.
pub struct ParameterKindChanged;

impl Rule for ParameterKindChanged {
    fn id(&self) -> &'static str {
        "PARAMETER_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Signature
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed the kind of parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.changed_kinds())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
