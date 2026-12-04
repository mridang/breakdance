//! The breakage rule for a public type, member or constructor that a new version removes.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public member, type or constructor that the old version had and the new one lacks.
///
/// Old: `public void Fetch()` on `Client`. New: `Fetch` is deleted.
///
/// Why it breaks users: every caller that names the removed member fails to compile, and a
/// binary built against the old assembly fails at load time.
///
/// Exceptions: members hidden with `EditorBrowsable(Never)` or internal, and an overload that
/// stays callable on the new side with optional parameters added at the end.
pub struct ObjectDeclarationRemoved;

impl Rule for ObjectDeclarationRemoved {
    fn id(&self) -> &'static str {
        "OBJECT_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(Hit::findings(change.removed(|m| m.is_public_api()), self))
    }
}
