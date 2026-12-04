//! The CLASS_KIND_CHANGED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public type whose kind changes between class, interface, enum and annotation type.
/// Example: `public class Shape {}` becomes `public interface Shape {}`.
/// It breaks users because code that extends, implements or instantiates the type no longer
/// compiles.
/// Exceptions: a type that keeps its kind, and a type missing from the new side, which
/// OBJECT_DECLARATION_REMOVED reports.
pub struct ClassKindChanged;

impl Rule for ClassKindChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Kind
    }

    fn id(&self) -> &'static str {
        "CLASS_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed to another kind of type"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.kind_changed_types()))
    }
}
