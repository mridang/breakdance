//! MEMBER_BECAME_INSTANCE: a method that was static or a classmethod now takes its receiver.
//! The shared scope check and the scope kinds live in `scope.rs`.
use super::scope::{MESSAGE, Scope, check_scope};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a static method or a classmethod that becomes an instance method, so it now expects a
/// receiver.
/// Old: `@staticmethod def m()`; new: `def m(self)`.
/// Calls such as `Class.m()` that worked before fail because the receiver is missing.
/// Exceptions: a member whose scope does not change, and an instance method that becomes static
/// (see `MemberBecameStatic`).
pub struct MemberBecameInstance;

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
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        check_scope(self, conn, pair, |s| s == Scope::Instance)
    }
}
