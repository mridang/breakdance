//! The METHOD_ADDED_TO_INTERFACE breakage rule, one of the Java rules over the IR.

use super::abstract_added::abstract_method_added;
use super::breakage::run;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

fn interface_method_added(old: &Side, new: &Side) -> Vec<String> {
    abstract_method_added(old, new, SymbolKind::Interface)
}

/// Catches a public interface that gains an abstract method the old side did not have.
/// Example: `interface Store { void save(); }` gains `void delete();`.
/// It does not break existing callers, which still load and run, but every implementer must now
/// define the method, so it is reported for review.
/// Exceptions: default, static and private methods, which need no implementer, and interfaces that
/// were not public before.
pub struct MethodAddedToInterface;

impl Rule for MethodAddedToInterface {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "METHOD_ADDED_TO_INTERFACE"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} gained an abstract method that implementations must define"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, interface_method_added)
    }
}
