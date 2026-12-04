//! The PHP rule PROPERTY_DEFAULT_CHANGED: A property's default value changes. A missing default
//! reads as `null`, so no default and `null` are the same.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A property's default value changes. A missing default reads as `null`, so no default and `null`
/// are the same.
///
/// Example: `public $mode = 'a';` becomes `public $mode = 'b';`.
///
/// Breaks users whose code depends on the initial value of the property.
///
/// Exceptions: no default and an explicit `null` default are not a change.
pub struct PropertyDefaultChanged;

impl Rule for PropertyDefaultChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PROPERTY_DEFAULT_CHANGED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Value
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "property {symbol} default changed: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.property_default_changed()))
    }
}
