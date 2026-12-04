//! The CLASS_ABSTRACT_ADDED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public class that gains the abstract modifier.
/// Example: `public class Shape {}` becomes `public abstract class Shape {}`.
/// It breaks users because every `new Shape()` in their code stops compiling.
/// Exceptions: a class that was already abstract, and interfaces and enums, which are not classes
/// here.
pub struct ClassAbstractAdded;

impl Rule for ClassAbstractAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "CLASS_ABSTRACT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became abstract"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.classes_made_abstract()))
    }
}
