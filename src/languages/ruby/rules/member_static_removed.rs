//! The Ruby member scope rule: a public singleton method or property that becomes an instance member.

use super::finding::finding;
use super::scope::scope_changed;
use super::symbols::symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public singleton method or property that becomes an instance member.
///
/// Example: old `def self.build`, new `def build` reports `public Method Client.build became an
/// instance member`.
///
/// It breaks users because `Client.build` raises `NoMethodError` once the member is an instance
/// one.
/// Exceptions: a member with no twin in the other scope is not a scope change and is left to
/// `OBJECT_DECLARATION_REMOVED`.
pub(crate) struct MemberStaticRemoved;

impl Rule for MemberStaticRemoved {
    fn category(&self) -> Category {
        Category::Modifier
    }

    fn id(&self) -> &'static str {
        "MEMBER_STATIC_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became an instance member"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        Ok(scope_changed(&old, &new, false)
            .into_iter()
            .map(|(o, n)| finding(self, o, n, &[]))
            .collect())
    }
}
