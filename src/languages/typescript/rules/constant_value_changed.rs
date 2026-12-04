//! CONSTANT_VALUE_CHANGED: a constant or variable with a value gets another value.

use super::facts::change::Change;
use super::facts::group::Group;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// CONSTANT_VALUE_CHANGED: a constant or variable with a value has another value.
///
/// Example: old `export const RETRIES = 3;`, new `export const RETRIES = 5;`.
/// Why: code that depends on the old value, such as a literal type or a switch, changes behaviour.
/// Exceptions: a value that is not recorded on one side, and values of other groups.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Value
    }

    fn message(&self) -> &'static str {
        "{symbol} value changed: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| p.both_are(Group::Value))
            .filter_map(|p| p.changed_value())
            .collect::<Hits>()
            .findings(self))
    }
}
