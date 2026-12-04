//! The PHP rule CLASS_INTERNAL_ADDED: A class, interface or trait is newly marked `@internal` in
//! its documentation.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A class, interface or trait is newly marked `@internal` in its documentation.
///
/// Example: a class whose PHPDoc gains `@internal`.
///
/// Breaks users because the symbol is no longer part of the public surface and may change without
/// notice.
///
/// Exceptions: a symbol that was already `@internal` is not reported again.
pub struct ClassInternalAdded;

impl Rule for ClassInternalAdded {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "CLASS_INTERNAL_ADDED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "{symbol} became {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.class_became_internal()))
    }
}
