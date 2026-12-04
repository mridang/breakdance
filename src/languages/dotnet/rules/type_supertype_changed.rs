//! The review rule for a type whose base type or implemented interfaces change.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Flags a type whose base type or list of interfaces changes.
///
/// Old: `class Client : Base`. New: `class Client : Base, IDisposable`.
///
/// Why it needs review: a new interface may add members that implementers must provide (those are
/// caught by `INTERFACE_MEMBER_ADDED`), and a removed one breaks code that relies on the
/// conversion.
///
/// Exceptions: types whose base list is the same on both sides, including the order of the
/// interfaces.
pub struct TypeSupertypeChanged;

impl Rule for TypeSupertypeChanged {
    fn id(&self) -> &'static str {
        "TYPE_SUPERTYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn category(&self) -> Category {
        Category::Supertype
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed its base types or interfaces"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.supertypes_changed())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
