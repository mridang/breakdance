//! The Ruby visibility rule: a public member that is narrowed to protected or private.

use super::finding::finding;
use super::symbols::{matched, rank, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public member that becomes protected or private.
///
/// Example: old `def secret` (public), new `private def secret` reports `public Method
/// Client#secret was narrowed from public to private`.
///
/// It breaks users because callers that use the member with an explicit receiver now raise
/// `NoMethodError`. Exceptions: widening
/// (private to public) is not reported, and a member whose visibility is unknown on either side is
/// not compared.
pub(crate) struct VisibilityNarrowed;

impl Rule for VisibilityNarrowed {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was narrowed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            let (Some(from), Some(to)) = (o.visibility, n.visibility) else {
                continue;
            };
            if let (Some(before), Some(after)) = (rank(from), rank(to)) {
                if after < before {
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
