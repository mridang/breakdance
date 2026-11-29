//! The FIELD_NOW_FINAL breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::modifier_changed;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// A non-final field of a public container becomes final, so it can no longer be assigned outside
/// its initialiser.
fn field_now_final(old: &Side, new: &Side) -> Vec<String> {
    modifier_changed(old, new, SymbolKind::Field, Modifier::Final, true)
}

/// Catches a public or protected field of a public class that becomes final.
/// Example: `public int count;` becomes `public final int count;`.
/// It breaks users because assignments to the field outside its initialiser stop compiling.
/// Exceptions: fields that were already final, and fields of a non-public container.
pub struct FieldNowFinal;

impl Rule for FieldNowFinal {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "FIELD_NOW_FINAL"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, field_now_final)
    }
}
