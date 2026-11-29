//! The ENUM_CONSTANT_REMOVED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::facts::Side;
use super::removal::removal;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// Any constant of a public enum, whatever its access.
fn enum_constant_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| own && m.kind == Some(SymbolKind::EnumMember),
        false,
    )
}

/// Catches an enum constant of a public enum, whatever its access, that the new side no longer has.
/// Example: `enum Color { RED, GREEN }` becomes `enum Color { RED }`.
/// It breaks users because references to `Color.GREEN` stop compiling and switches lose a case.
/// Exceptions: constants of an enum that is itself removed, which OBJECT_REMOVED reports.
pub struct EnumConstantRemoved;

impl Rule for EnumConstantRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "ENUM_CONSTANT_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, enum_constant_removed)
    }
}
