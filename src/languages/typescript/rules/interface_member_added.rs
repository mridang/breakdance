//! INTERFACE_MEMBER_ADDED: a required member is added to an interface that exists on both sides.

use super::facts::change::Change;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// INTERFACE_MEMBER_ADDED: a required member is added to an interface that exists on both sides.
///
/// Example: old `interface Store { get(key: string): string }`, new adds `  delete(key: string):
/// void`.
/// Why: every type that implements the interface must add the member, or stops compiling.
/// Exceptions: optional members, and members of a container that is not an interface on both
/// sides.
pub struct InterfaceMemberAdded;

impl Rule for InterfaceMemberAdded {
    fn id(&self) -> &'static str {
        "INTERFACE_MEMBER_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{symbol} was added as a required interface member"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let (old, new) = (change.old(), change.new());
        Ok(new
            .members()
            .iter()
            .filter(|m| {
                m.is_public()
                    && !m.optional
                    && !old.has_path(&m.path)
                    && old.is_interface(m.parent_name())
                    && new.is_interface(m.parent_name())
            })
            .map(|m| m.hit(""))
            .collect::<Hits>()
            .findings(self))
    }
}
