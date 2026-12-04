//! MEMBER_READONLY_ADDED: an existing property gains `readonly`.

use super::facts::change::Change;
use super::facts::group::Group;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_READONLY_ADDED: an existing property gains `readonly`.
///
/// Example: old `name: string;`, new `readonly name: string;`.
/// Why: assignments to the property stop compiling.
/// Exceptions: a property that was already readonly, and members that are not properties.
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
        "{symbol} became readonly"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| p.both_are(Group::Property) && p.new.readonly && !p.old.readonly)
            .map(|p| p.new.hit("readonly"))
            .collect::<Hits>()
            .findings(self))
    }
}
