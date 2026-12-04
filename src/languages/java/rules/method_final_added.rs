//! The METHOD_FINAL_ADDED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected method of a public class, declared or inherited, that becomes
/// final.
/// Example: `public void run()` becomes `public final void run()`.
/// It breaks users because every subclass that overrides the method stops compiling.
/// Exceptions: methods that were already final, and private or package-private methods.
pub struct MethodFinalAdded;

impl Rule for MethodFinalAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "METHOD_FINAL_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public or protected method in {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.methods_made_final()))
    }
}
