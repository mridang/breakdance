//! The breakage rule for a field that gains the `readonly` modifier.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a field that gains the `readonly` modifier.
///
/// Old: `public int Count;`. New: `public readonly int Count;`.
///
/// Why it breaks users: assignments to the field from outside the type no longer compile.
///
/// Exceptions: fields that were already readonly, and non-field symbols.
pub struct MemberReadonlyAdded;

impl Rule for MemberReadonlyAdded {
    fn id(&self) -> &'static str {
        "MEMBER_READONLY_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became readonly"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.became_readonly_field())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
