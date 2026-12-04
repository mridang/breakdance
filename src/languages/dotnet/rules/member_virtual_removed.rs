//! The breakage rule for an API member that stops being `virtual` or `abstract`.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an API member that was `virtual` or `abstract` and is neither on the new side.
///
/// Old: `public virtual void Fetch()`. New: `public void Fetch()`.
///
/// Why it breaks users: a subclass that overrides `Fetch` no longer overrides anything, and the
/// override now fails to compile.
///
/// Exceptions: a member that stays `virtual`, `abstract` or `override`, and non-API members.
pub struct MemberVirtualRemoved;

impl Rule for MemberVirtualRemoved {
    fn id(&self) -> &'static str {
        "MEMBER_VIRTUAL_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} is no longer virtual"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.lost_override_point())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
