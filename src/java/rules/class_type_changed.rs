//! The CLASS_TYPE_CHANGED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::{is_type, public_pairs};
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A public type changes between class, interface, enum and annotation.
fn class_type_changed(old: &Side, new: &Side) -> Vec<String> {
    public_pairs(old, new)
        .filter(|(o, n)| is_type(o.kind) && is_type(n.kind) && o.kind != n.kind)
        .map(|(o, _)| o.qualified.clone())
        .collect()
}

/// Catches a public type whose kind changes between class, interface, enum and annotation type.
/// Example: `public class Shape {}` becomes `public interface Shape {}`.
/// It breaks users because code that extends, implements or instantiates the type no longer
/// compiles.
/// Exceptions: a type that keeps its kind, and a type missing from the new side, which
/// OBJECT_REMOVED reports.
pub struct ClassTypeChanged;

impl Rule for ClassTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "CLASS_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed to another kind of type"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, class_type_changed)
    }
}
