//! The FIELD_REMOVED_IN_SUPERCLASS breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::public_or_protected;
use super::facts::Side;
use super::removal::removal;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

fn field_removed_in_superclass(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| {
            !own && matches!(m.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                && public_or_protected(m)
        },
        true,
    )
}

/// Catches a public class that no longer inherits a public or protected field from its superclass.
/// Example: `class Child extends Base` loses `public int count` when `Base` drops it.
/// It breaks users because reads of the inherited field through the child stop compiling.
/// Exceptions: a field the class declares itself, and a field its superclass still has.
pub struct FieldRemovedInSuperclass;

impl Rule for FieldRemovedInSuperclass {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "FIELD_REMOVED_IN_SUPERCLASS"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} no longer inherits a public or protected field"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, field_removed_in_superclass)
    }
}
