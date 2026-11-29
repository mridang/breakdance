//! The FIELD_NOW_INSTANCE breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::modifier_changed;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

fn field_now_instance(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Field, Modifier::Static, false)
}

/// Catches a public or protected static field of a public class that becomes an instance field.
/// Example: `public static int count;` becomes `public int count;`.
/// It breaks users because reads through the type, such as `Type.count`, stop compiling.
/// Exceptions: fields that stay static, and fields of a non-public container.
pub struct FieldNowInstance;

impl Rule for FieldNowInstance {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "FIELD_NOW_INSTANCE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} stopped being static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, field_now_instance)
    }
}
