//! The Ruby member scope rule: a public instance method or property that becomes a singleton member.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public instance method or property that becomes a singleton member.
///
/// Example: old `def build`, new `def self.build` reports `public Method Client#build became
/// static`.
///
/// It breaks users because `client.build` raises `NoMethodError` once the member is a singleton
/// one.
/// Exceptions: a member with no twin in the other scope is not a scope change and is left to
/// `OBJECT_DECLARATION_REMOVED`.
pub(crate) struct MemberStaticAdded;

impl Rule for MemberStaticAdded {
    fn category(&self) -> Category {
        Category::Modifier
    }

    fn id(&self) -> &'static str {
        "MEMBER_STATIC_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        Ok(old
            .scope_changes(&new, true)
            .iter()
            .map(|c| c.finding(self, &[]))
            .collect())
    }
}
