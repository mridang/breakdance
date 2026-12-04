//! The CONSTANT_VALUE_CHANGED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected constant of a public class whose value differs on the new side.
/// Example: `public static final int MAX = 3;` becomes `... = 4;`.
/// It breaks users because compiled callers inline the old value and keep it until they are
/// rebuilt.
/// Exceptions: constants with the same value, and constants of a non-public container.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Value
    }

    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed constant value"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.constant_values_changed()))
    }
}
