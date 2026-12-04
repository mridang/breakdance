//! The METHOD_DECLARATION_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected method declared by a public class that the new side no longer has,
/// including one whose parameter list changed.
/// Example: `public void run(int n)` becomes `public void run()`.
/// It breaks users because every call to the method stops compiling.
/// Exceptions: methods the class still inherits (see METHOD_REMOVED_IN_SUPERCLASS), and private
/// methods.
pub struct MethodDeclarationRemoved;

impl Rule for MethodDeclarationRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "METHOD_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.declared_methods_removed()))
    }
}
