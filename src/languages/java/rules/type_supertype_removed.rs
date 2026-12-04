//! The TYPE_SUPERTYPE_REMOVED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public type that no longer reaches a direct supertype it had, neither directly nor
/// through a new supertype.
/// Example: `class Circle extends Shape` becomes `class Circle {}`.
/// It breaks users because code that assigns the type to the old supertype stops compiling.
/// Exceptions: a supertype still reached through a new supertype, and a type removed entirely.
pub struct TypeSupertypeRemoved;

impl Rule for TypeSupertypeRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Supertype
    }

    fn id(&self) -> &'static str {
        "TYPE_SUPERTYPE_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} no longer has a supertype it had"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.supertypes_removed()))
    }
}
