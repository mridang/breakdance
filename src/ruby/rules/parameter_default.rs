//! The Ruby default rule: an optional parameter whose default value changes, reported for review.

use super::finding::finding;
use super::params::same_name;
use super::symbols::{callable, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// Catches an optional parameter whose default value changes. It is a review finding, not a
/// breaking one.
///
/// Example: old `def run(retries: 3)`, new `def run(retries: 5)` reports `parameter retries default
/// changed from 3 to 5`.
///
/// It is reported for review because omitted arguments now mean something else, but every existing
/// call still compiles and runs.
/// Exceptions: required parameters, and defaults that are the same on both sides, are not reported.
pub(crate) struct ParameterChangedDefault;

impl Rule for ParameterChangedDefault {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_DEFAULT"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} default changed from {from} to {to}"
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
            for p in &before {
                let Some(q) = same_name(&p.name, &after) else {
                    continue;
                };
                if p.optional && q.optional && p.default_text != q.default_text {
                    let from = p.default_text.as_deref().unwrap_or("none");
                    let to = q.default_text.as_deref().unwrap_or("none");
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("param", p.name.as_str()), ("from", from), ("to", to)],
                    ));
                }
            }
        }
        Ok(out)
    }
}
