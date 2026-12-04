//! The CONSTANT_VALUE_CHANGED rule: a public Go constant has a different value.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public constant is in both snapshots with two different recorded values.
///
/// It catches a public constant whose value text in the new snapshot differs from the old one.
/// A constant with no recorded value on either side is never reported.
///
/// Example: `MaxSize` was `1024` and is now `2048`. The rule reports
/// `public MaxSize changed value: 1024 -> 2048`.
///
/// It breaks users because code that depends on the old value, such as a buffer size or a
/// protocol number, now behaves differently without any compile error.
///
/// Exceptions: a constant whose value is the same on both sides is not reported.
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
        "public {symbol} changed value: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_constant() && pair.new.is_constant() && pair.value_changed())
            .map(|pair| Hit::about(pair.new, pair.value_transition()));
        Ok(hits.map(|hit| hit.into_finding(self)).collect())
    }
}
