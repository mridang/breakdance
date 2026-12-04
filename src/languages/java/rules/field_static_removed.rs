//! The FIELD_STATIC_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected static field of a public class that becomes an instance field.
/// Example: `public static int count;` becomes `public int count;`.
/// It breaks users because reads through the type, such as `Type.count`, stop compiling.
/// Exceptions: fields that stay static, and fields of a non-public container.
pub struct FieldStaticRemoved;

impl Rule for FieldStaticRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "FIELD_STATIC_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} stopped being static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.fields_made_instance()))
    }
}
