//! The TYPE_NESTED_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected type nested in a public class that the new side no longer has.
/// Example: `public static class Inner {}` inside `Outer` is deleted.
/// It breaks users because references to `Outer.Inner` stop compiling.
/// Exceptions: nested types of a non-public container, and private nested types.
pub struct TypeNestedRemoved;

impl Rule for TypeNestedRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "TYPE_NESTED_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.nested_types_removed()))
    }
}
