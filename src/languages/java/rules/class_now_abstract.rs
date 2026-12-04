//! The CLASS_NOW_ABSTRACT breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::gains;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// A public class gains the abstract modifier.
fn class_now_abstract(old: &Side, new: &Side) -> Vec<String> {
    gains(old, new, SymbolKind::Class, Modifier::Abstract)
}

/// Catches a public class that gains the abstract modifier.
/// Example: `public class Shape {}` becomes `public abstract class Shape {}`.
/// It breaks users because every `new Shape()` in their code stops compiling.
/// Exceptions: a class that was already abstract, and interfaces and enums, which are not classes
/// here.
pub struct ClassNowAbstract;

impl Rule for ClassNowAbstract {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "CLASS_NOW_ABSTRACT"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became abstract"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, class_now_abstract)
    }
}
