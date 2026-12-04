//! The METHOD_STATIC_ADDED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected method of a public class that gains the static modifier.
/// Example: `public void run()` becomes `public static void run()`.
/// It breaks users because instance calls such as `obj.run()` stop compiling.
/// Exceptions: methods that were already static, and members of a non-public container.
pub struct MethodStaticAdded;

impl Rule for MethodStaticAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "METHOD_STATIC_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.methods_made_static()))
    }
}
