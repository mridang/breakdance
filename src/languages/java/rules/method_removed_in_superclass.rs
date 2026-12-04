//! The METHOD_REMOVED_IN_SUPERCLASS breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::public_or_protected;
use super::facts::Side;
use super::removal::removal;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

fn method_removed_in_superclass(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| !own && m.kind == Some(SymbolKind::Method) && public_or_protected(m),
        true,
    )
}

/// Catches a public class that no longer inherits a public or protected method from a superclass.
/// Example: `class Child extends Base` loses `public void run()` when `Base` drops it.
/// It breaks users because calls to the inherited method through the child stop compiling.
/// Exceptions: a method the class declares itself, and a method its superclass still has.
pub struct MethodRemovedInSuperclass;

impl Rule for MethodRemovedInSuperclass {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "METHOD_REMOVED_IN_SUPERCLASS"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} no longer inherits a public or protected method"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, method_removed_in_superclass)
    }
}
