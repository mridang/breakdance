//! The METHOD_STATIC_REMOVED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::modifier_changed;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

fn method_now_instance(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Method, Modifier::Static, false)
}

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
        run(self, conn, pair, method_now_instance)
    }
}
