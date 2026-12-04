//! The RETURN_TYPE_CHANGED rule: a public Go function or method changed its result type.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public function or method has a different result type, or no longer has one.
///
/// It catches a public symbol with a recorded return type whose return type is different in the
/// new snapshot, or is missing there. A symbol that never had a return type is not reported.
///
/// Example: `Count() int` became `Count() int64`. The rule reports
/// `public example.com/lib.Count changed result type: int -> int64`.
///
/// It breaks users because callers that store or compare the result no longer type-check.
///
/// Exceptions: a return type that is unchanged is not reported.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed result type: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change.public_pairs().into_iter().filter_map(|pair| {
            pair.return_change()
                .map(|detail| Hit::about(pair.new, detail))
        });
        Ok(hits.map(|hit| hit.into_finding(self)).collect())
    }
}
