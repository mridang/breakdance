//! The FIELD_TYPE_CHANGED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected field or constant of a public class whose declared type changes.
/// Example: `public int count;` becomes `public long count;`.
/// It breaks users because code that reads or assigns the field with the old type stops compiling.
/// Exceptions: fields with the same type text, and fields of a non-public container.
pub struct FieldTypeChanged;

impl Rule for FieldTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Type
    }

    fn id(&self) -> &'static str {
        "FIELD_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed type"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.field_type_changes()))
    }
}
