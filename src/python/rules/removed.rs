//! OBJECT_REMOVED (Griffe's ObjectRemovedBreakage): a public member of a shared container in the
//! old snapshot has no member with the same qualified name in the new one.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public member of a container that both snapshots share and the new snapshot no longer
/// has.
/// Old: `pkg.mod.f` is a public function; new: `pkg.mod` has no `f`. Old: `class C` with a public
/// method `m`; new: `m` is gone.
/// Callers that import or call the member fail at import or call time.
/// Exceptions: members of a private container, and members of a container that is missing from one
/// side.
pub struct ObjectRemoved;

const MESSAGE: &str = "public {kind} {symbol} was removed";

impl Rule for ObjectRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "OBJECT_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        Ok(cmp
            .old_members()
            .into_iter()
            .filter(|m| m.new.is_none())
            .map(|m| finding(self, m.old, ""))
            .collect())
    }
}
