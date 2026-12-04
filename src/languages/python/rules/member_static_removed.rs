//! MEMBER_STATIC_REMOVED: a static method or a classmethod becomes an instance method, so it now
//! expects a receiver.

use super::facts::{Comparison, Scope};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a static method or a classmethod that becomes an instance method, so it now expects a
/// receiver.
/// Old: `@staticmethod def m()`; new: `def m(self)`.
/// Calls such as `Class.m()` that worked before fail because the receiver is missing.
/// Exceptions: a member whose scope does not change, and an instance method that becomes static
/// (see `MemberStaticAdded`).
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
        "member {symbol} changed scope: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.scope_findings(conn, self, |s| s == Scope::Instance)
    }
}
