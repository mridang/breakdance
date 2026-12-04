//! The CONSTRUCTOR_DECLARATION_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected constructor of a public class that the new side no longer has.
/// Example: `public Shape(int n)` is removed and only `public Shape()` remains.
/// It breaks users because `new Shape(n)` stops compiling.
/// Exceptions: a constructor that is still present with the same parameters, and private
/// constructors.
pub struct ConstructorDeclarationRemoved;

impl Rule for ConstructorDeclarationRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "CONSTRUCTOR_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.declared_constructors_removed()))
    }
}
