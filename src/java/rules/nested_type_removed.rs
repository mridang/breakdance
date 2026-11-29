//! The NESTED_TYPE_REMOVED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::{is_type, public_or_protected};
use super::facts::Side;
use super::removal::removal;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

fn nested_type_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| own && is_type(m.kind) && public_or_protected(m),
        false,
    )
}

/// Catches a public or protected type nested in a public class that the new side no longer has.
/// Example: `public static class Inner {}` inside `Outer` is deleted.
/// It breaks users because references to `Outer.Inner` stop compiling.
/// Exceptions: nested types of a non-public container, and private nested types.
pub struct NestedTypeRemoved;

impl Rule for NestedTypeRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "NESTED_TYPE_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, nested_type_removed)
    }
}
