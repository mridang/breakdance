//! The breakage rule for a new bound on an existing type parameter.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a new bound on an existing type parameter, matched by name.
///
/// Old: `public class Box<T>`. New: `public class Box<T> where T : IDisposable`.
///
/// Why it breaks users: an existing `Box<Stream>` or `Box<int>` no longer satisfies the constraint.
///
/// Exceptions: a bound that was already present, and type parameters whose count or names change
/// (those are reported by `GENERIC_PARAMETERS_CHANGED`).
pub struct GenericConstraintAdded;

impl Rule for GenericConstraintAdded {
    fn id(&self) -> &'static str {
        "GENERIC_CONSTRAINT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} added a constraint to the type parameter {type_param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .flat_map(|pairing| pairing.added_constraints())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
