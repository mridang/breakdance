//! The CLASS_NOW_FINAL breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::gains;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// A public class gains the final modifier.
fn class_now_final(old: &Side, new: &Side) -> Vec<String> {
    gains(old, new, SymbolKind::Class, Modifier::Final)
}

/// Catches a public class that gains the final modifier.
/// Example: `public class Base {}` becomes `public final class Base {}`.
/// It breaks users because every subclass of the class stops compiling.
/// Exceptions: a class that was already final.
pub struct ClassNowFinal;

impl Rule for ClassNowFinal {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "CLASS_NOW_FINAL"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, class_now_final)
    }
}
