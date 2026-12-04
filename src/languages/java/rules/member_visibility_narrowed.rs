//! The MEMBER_VISIBILITY_NARROWED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected method, constructor, field, constant or enum constant of a public
/// class that narrows to a lower access level.
/// Example: `public void run()` becomes `private void run()`.
/// It breaks users because callers outside the class can no longer reach the member.
/// Exceptions: members of a non-public container, and members whose kind changed on the same id.
pub struct MemberVisibilityNarrowed;

impl Rule for MemberVisibilityNarrowed {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Narrowed
    }

    fn id(&self) -> &'static str {
        "MEMBER_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became less accessible"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.narrowed_members()))
    }
}
