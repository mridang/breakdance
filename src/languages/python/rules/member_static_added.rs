//! MEMBER_STATIC_ADDED: a method that took its receiver becomes a static method or a classmethod.

use super::facts::{Comparison, Scope};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an instance method that becomes a static method or a classmethod, so it no longer takes
/// the receiver. Old: `def m(self)`; new: `@staticmethod def m()`. Calls through an instance, such
/// as `obj.m()`, no longer bind the receiver as the first argument. Exceptions: a member whose
/// scope does not change, and a move from static to classmethod is reported here too.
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
        "member {symbol} changed scope: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Comparison::load(conn, pair)?.scope_findings(conn, self, |s| s != Scope::Instance)
    }
}
