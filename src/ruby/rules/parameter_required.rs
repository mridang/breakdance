//! The Ruby required rule: an optional parameter that becomes required.

use super::finding::finding;
use super::params::same_name;
use super::symbols::{callable, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// Catches an optional parameter that becomes required.
///
/// Example: old `def run(a = 1)`, new `def run(a)` reports `public Method Client#run parameter a
/// became required`.
///
/// It breaks users because calls that omit the parameter raise `ArgumentError`.
/// Exceptions: a parameter that is required on both sides, and a new optional parameter, are not
/// reported.
pub(crate) struct ParameterBecameRequired;

impl Rule for ParameterBecameRequired {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_BECAME_REQUIRED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} became required"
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
                if let Some(q) = same_name(&p.name, &after) {
                    if p.optional && !q.optional {
                        out.push(finding(self, o, n, &[("param", p.name.as_str())]));
                    }
                }
            }
        }
        Ok(out)
    }
}
