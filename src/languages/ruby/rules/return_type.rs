//! The Ruby return rule: a method whose declared return type text changes.

use super::finding::finding;
use super::return_text::return_text;
use super::symbols::{callable, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a method whose declared return type text changes.
///
/// Example: RBS `() -> String` becoming `() -> Integer` reports `public Method Client#name changed
/// return type from String to Integer`.
///
/// It breaks users because callers that rely on the old return type no longer type-check or behave
/// the same.
/// Exceptions: a method with no declared return type on either side is not compared.
pub(crate) struct ReturnChangedType;

impl Rule for ReturnChangedType {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "RETURN_CHANGED_TYPE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed return type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            if let (Some(from), Some(to)) = (return_text(conn, o.id)?, return_text(conn, n.id)?) {
                if from != to {
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("from", from.as_str()), ("to", to.as_str())],
                    ));
                }
            }
        }
        Ok(out)
    }
}
