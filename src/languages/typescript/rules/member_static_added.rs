//! MEMBER_STATIC_ADDED: an instance member gains `static`.

use super::facts::change::Change;
use super::facts::group::Group;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_STATIC_ADDED: an instance member gains `static`.
///
/// Example: old `  greet(): string`, new `  static greet(): string`.
/// Why: `obj.greet()` stops compiling.
/// Exceptions: members that are static on both sides, and kinds other than callables and
/// properties.
pub struct MemberStaticAdded;

impl Rule for MemberStaticAdded {
    fn id(&self) -> &'static str {
        "MEMBER_STATIC_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| {
                p.both_satisfy(Group::is_member_group) && p.new.is_static && !p.old.is_static
            })
            .map(|p| p.new.hit(""))
            .collect::<Hits>()
            .findings(self))
    }
}
