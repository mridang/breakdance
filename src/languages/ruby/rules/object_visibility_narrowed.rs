//! The Ruby visibility rule: a public member that is narrowed to protected or private.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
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
pub(crate) struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    fn category(&self) -> Category {
        Category::Narrowed
    }

    fn id(&self) -> &'static str {
        "OBJECT_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was narrowed from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            Ok(match (c.old.visibility(), c.new.visibility()) {
                (Some(from), Some(to)) if c.visibility_narrowed() => {
                    vec![c.finding(self, &[("from", from.as_str()), ("to", to.as_str())])]
                }
                _ => Vec::new(),
            })
        })
    }
}
