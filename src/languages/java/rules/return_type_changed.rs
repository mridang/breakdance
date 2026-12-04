//! The RETURN_TYPE_CHANGED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected method of a public class whose result type changes.
/// Example: `public int size()` becomes `public long size()`.
/// It breaks users because callers that use the old result type stop compiling.
/// Exceptions: methods where either side has no recorded result type, and methods of a non-public
/// container.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Type
    }

    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed return type"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.return_type_changes()))
    }
}
