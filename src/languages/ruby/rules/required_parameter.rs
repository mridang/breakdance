//! The Ruby required-parameter rule: a callable that gains a required positional or keyword
//! parameter.

use super::finding::finding;
use super::param_diff::added_required;
use super::symbols::{callable, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a method that gains a required positional or keyword parameter.
///
/// Example: old `def run(a)`, new `def run(a, b)` reports `public Method Client#run gained required
/// parameter b`.
///
/// It breaks users because every existing call that omits the new parameter raises `ArgumentError`.
/// Exceptions: optional parameters are not reported.
pub(crate) struct RequiredParameterAdded;

impl Rule for RequiredParameterAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "REQUIRED_PARAMETER_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} gained required parameter {param}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if !callable(o) {
                continue;
            }
            let before = schema::params_of(conn, o.id)?;
            let after = schema::params_of(conn, n.id)?;
            for name in added_required(&before, &after) {
                out.push(finding(self, o, n, &[("param", name.as_str())]));
            }
        }
        Ok(out)
    }
}
