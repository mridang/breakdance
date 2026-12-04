//! The FIELD_DECLARATION_REMOVED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::public_or_protected;
use super::facts::Side;
use super::removal::removal;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

fn field_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| {
            own && matches!(m.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                && public_or_protected(m)
        },
        false,
    )
}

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
        run(self, conn, pair, field_removed)
    }
}
