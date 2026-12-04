//! The SUPERCLASS_METHOD_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public class that no longer inherits a public or protected method from a superclass.
/// Example: `class Child extends Base` loses `public void run()` when `Base` drops it.
/// It breaks users because calls to the inherited method through the child stop compiling.
/// Exceptions: a method the class declares itself, and a method its superclass still has.
pub struct SuperclassMethodRemoved;

impl Rule for SuperclassMethodRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "SUPERCLASS_METHOD_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} no longer inherits a public or protected method"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.inherited_methods_removed()))
    }
}
