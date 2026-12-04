//! TYPE_SUPERTYPE_REMOVED: a class or interface stops extending or implementing a type.

use super::facts::change::Change;
use super::facts::group::Group;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// TYPE_SUPERTYPE_REMOVED: a class or interface stops extending or implementing a type.
///
/// Example: old `class Store extends Base {}`, new `class Store {}`.
/// Why: code that assigns a `Store` to a `Base`, or relies on its members, stops compiling.
/// Exceptions: a base that is still listed, even under a different spelling that resolves to the
/// same target name.
pub struct TypeSupertypeRemoved;

impl Rule for TypeSupertypeRemoved {
    fn id(&self) -> &'static str {
        "TYPE_SUPERTYPE_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Supertype
    }

    fn message(&self) -> &'static str {
        "{symbol} no longer extends or implements {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| p.old_satisfies(Group::is_class_or_interface))
            .flat_map(|p| p.dropped_bases())
            .collect::<Hits>()
            .findings(self))
    }
}
