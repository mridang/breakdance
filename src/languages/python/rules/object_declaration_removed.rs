//! OBJECT_DECLARATION_REMOVED (Griffe's ObjectRemovedBreakage): a public member of a shared
//! container in the old snapshot has no member with the same qualified name in the new one.

use super::facts::{Comparison, Report};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public member of a container that both snapshots share and the new snapshot no longer
/// has.
/// Old: `pkg.mod.f` is a public function; new: `pkg.mod` has no `f`. Old: `class C` with a public
/// method `m`; new: `m` is gone.
/// Callers that import or call the member fail at import or call time.
/// Exceptions: members of a private container, and members of a container that is missing from one
/// side.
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
        let report = Report::of(self);
        Ok(Comparison::load(conn, pair)?
            .removed_members()
            .into_iter()
            .map(|member| report.about(member, ""))
            .collect())
    }
}
