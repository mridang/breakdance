//! The METHOD_NOW_STATIC breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::modifier_changed;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

fn method_now_static(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Method, Modifier::Static, true)
}

/// Catches a public or protected method of a public class that gains the static modifier.
/// Example: `public void run()` becomes `public static void run()`.
/// It breaks users because instance calls such as `obj.run()` stop compiling.
/// Exceptions: methods that were already static, and members of a non-public container.
pub struct MethodNowStatic;

impl Rule for MethodNowStatic {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "METHOD_NOW_STATIC"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, method_now_static)
    }
}
