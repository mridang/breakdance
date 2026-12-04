//! The METHOD_STATIC_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected static method of a public class that becomes an instance method.
/// Example: `public static int size()` becomes `public int size()`.
/// It breaks users because calls such as `Type.size()` stop compiling.
/// Exceptions: methods that stay static, and members of a non-public container.
pub struct MethodStaticRemoved;

impl Rule for MethodStaticRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "METHOD_STATIC_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} stopped being static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.methods_made_instance()))
    }
}
