//! The TYPE_SUPERTYPE_REMOVED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::public_pairs;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A direct supertype the public type had is not reached any more, directly or through a new
/// supertype. The supertype is compared by the name the IR gives it on each side.
fn supertype_removed(old: &Side, new: &Side) -> Vec<String> {
    public_pairs(old, new)
        .filter(|(o, _)| !o.supers.is_empty())
        .filter(|(o, _)| {
            let reached = new.reaches(&o.qualified);
            o.supers.iter().any(|t| !reached.contains(t))
        })
        .map(|(o, _)| o.qualified.clone())
        .collect()
}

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
        run(self, conn, pair, supertype_removed)
    }
}
