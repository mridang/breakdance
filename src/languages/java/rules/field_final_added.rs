//! The FIELD_FINAL_ADDED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected field of a public class that becomes final.
/// Example: `public int count;` becomes `public final int count;`.
/// It breaks users because assignments to the field outside its initialiser stop compiling.
/// Exceptions: fields that were already final, and fields of a non-public container.
pub struct FieldFinalAdded;

impl Rule for FieldFinalAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "FIELD_FINAL_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.fields_made_final()))
    }
}
