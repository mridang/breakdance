//! The ENUM_CONSTANT_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an enum constant of a public enum, whatever its access, that the new side no longer has.
/// Example: `enum Color { RED, GREEN }` becomes `enum Color { RED }`.
/// It breaks users because references to `Color.GREEN` stop compiling and switches lose a case.
/// Exceptions: constants of an enum that is itself removed, which
/// OBJECT_DECLARATION_REMOVED reports.
pub struct EnumConstantRemoved;

impl Rule for EnumConstantRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "ENUM_CONSTANT_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.enum_constants_removed()))
    }
}
