//! The breakage rule for a protected type, member or constructor that a new version removes.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a protected member, type or constructor that the old version had and the new one lacks.
///
/// Old: `protected void Reset()` on a non-sealed `Client`. New: `Reset` is deleted.
///
/// Why it breaks users: a subclass that overrides or calls the member no longer compiles, and
/// an override in a subclass no longer matches anything.
///
/// Exceptions: members hidden with `EditorBrowsable(Never)` or internal, and an overload that
/// stays callable on the new side with optional parameters added at the end.
pub struct ObjectProtectedRemoved;

impl Rule for ObjectProtectedRemoved {
    fn id(&self) -> &'static str {
        "OBJECT_PROTECTED_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "protected {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(Hit::findings(
            change.removed(|m| m.is_protected_api()),
            self,
        ))
    }
}
