//! The PHP rule TYPE_SUPERTYPE_REMOVED: A class, interface or trait loses an ancestor it had in the
//! old snapshot, direct or inherited.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A class, interface or trait loses an ancestor it had in the old snapshot, direct or inherited.
///
/// Example: `class A extends B` becomes `class A`, so `A` no longer has `B` as an ancestor.
///
/// Breaks users because code that relies on `A instanceof B`, or on the methods `B` supplies, stops
/// compiling or behaving the same.
///
/// Exceptions: an ancestor that is still reachable through another path is not reported.
pub struct TypeSupertypeRemoved;

impl Rule for TypeSupertypeRemoved {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "TYPE_SUPERTYPE_REMOVED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Supertype
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "{symbol} no longer has the ancestor {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.supertypes_removed()))
    }
}
