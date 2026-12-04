//! The INTERFACE_METHOD_ADDED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public interface that gains an abstract method the old side did not have.
/// Example: `interface Store { void save(); }` gains `void delete();`.
/// It does not break existing callers, which still load and run, but every implementer must now
/// define the method, so it is reported for review.
/// Exceptions: default, static and private methods, which need no implementer, and interfaces that
/// were not public before.
pub struct InterfaceMethodAdded;

impl Rule for InterfaceMethodAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Added
    }

    fn id(&self) -> &'static str {
        "INTERFACE_METHOD_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} gained an abstract method that implementations must define"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.abstract_methods_added_to_interfaces()))
    }
}
