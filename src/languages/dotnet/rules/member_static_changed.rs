//! The breakage rule for an API member that moves between `static` and instance.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an API member that changes between `static` and instance.
///
/// Old: `public void Fetch()`. New: `public static void Fetch()`.
///
/// Why it breaks users: `client.Fetch()` no longer binds, and `Client.Fetch()` no longer binds
/// the other way round.
///
/// Exceptions: members that keep the same static-ness, and non-API members.
pub struct MemberStaticChanged;

impl Rule for MemberStaticChanged {
    fn id(&self) -> &'static str {
        "MEMBER_STATIC_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed between static and instance"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.toggled_static())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
