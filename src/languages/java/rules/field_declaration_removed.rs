//! The FIELD_DECLARATION_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected field or constant declared by a public class that the new side no
/// longer has.
/// Example: `public static final int MAX = 3;` is deleted.
/// It breaks users because every read of the field stops compiling.
/// Exceptions: fields the class inherits (see FIELD_REMOVED_IN_SUPERCLASS), and private fields.
pub struct FieldDeclarationRemoved;

impl Rule for FieldDeclarationRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "FIELD_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.declared_fields_removed()))
    }
}
