//! MEMBER_STATIC_REMOVED: a static member loses `static`.

use super::facts::change::Change;
use super::facts::group::Group;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_STATIC_REMOVED: a static member loses `static`.
///
/// Example: old `  static greet(): string`, new `  greet(): string`.
/// Why: `Client.greet()` stops compiling.
/// Exceptions: members that are instance members on both sides, and kinds other than callables
/// and properties.
pub struct MemberStaticRemoved;

impl Rule for MemberStaticRemoved {
    fn id(&self) -> &'static str {
        "MEMBER_STATIC_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{symbol} became an instance member"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| {
                p.both_satisfy(Group::is_member_group) && p.old.is_static && !p.new.is_static
            })
            .map(|p| p.new.hit(""))
            .collect::<Hits>()
            .findings(self))
    }
}
