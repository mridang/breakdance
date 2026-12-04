//! The PHP rule INTERFACE_METHOD_ADDED: An interface declares a method that it did not declare
//! before.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// An interface declares a method that it did not declare before.
///
/// Example: `interface Store {}` becomes `interface Store { public function flush(); }`.
///
/// Breaks every class that implements the interface without the new method.
///
/// Exceptions: only methods of interfaces are checked; class methods are not.
pub struct InterfaceMethodAdded;

impl Rule for InterfaceMethodAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "INTERFACE_METHOD_ADDED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "method {symbol} was added to an interface"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge_added(self, |a| a.is_interface_method()))
    }
}
