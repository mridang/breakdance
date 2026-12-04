//! The Ruby member scope rules: a public member that moves between instance and singleton scope.

use super::finding::finding;
use super::scope::scope_changed;
use super::symbols::symbols;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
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
/// `OBJECT_REMOVED`.
pub(crate) struct MemberBecameStatic;

impl Rule for MemberBecameStatic {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "MEMBER_BECAME_STATIC"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        Ok(scope_changed(&old, &new, true)
            .into_iter()
            .map(|(o, n)| finding(self, o, n, &[]))
            .collect())
    }
}

/// Catches a public singleton method or property that becomes an instance member.
///
/// Example: old `def self.build`, new `def build` reports `public Method Client.build became an
/// instance member`.
///
/// It breaks users because `Client.build` raises `NoMethodError` once the member is an instance
/// one.
/// Exceptions: a member with no twin in the other scope is not a scope change and is left to
/// `OBJECT_REMOVED`.
pub(crate) struct MemberBecameInstance;

impl Rule for MemberBecameInstance {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "MEMBER_BECAME_INSTANCE"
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
