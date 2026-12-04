//! The Ruby parameter removal rule: a callable that stops accepting a parameter it used to take.

use super::finding::finding;
use super::param_diff::removed_parameters;
use super::symbols::{callable, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a method that no longer accepts a positional, keyword or catch-all parameter it used to
/// take.
///
/// Example: old `def run(a, b)`, new `def run(a)` reports `public Method Client#run lost parameter
/// b`.
///
/// It breaks users because a call that passes the removed parameter raises `ArgumentError`.
/// Exceptions: a removed positional parameter is fine when the new side takes a rest parameter, and
/// a removed keyword is fine
/// when the new side takes `**opts`.
pub(crate) struct ParameterRemoved;

impl Rule for ParameterRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} lost parameter {param}"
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
            for name in removed_parameters(&before, &after) {
                out.push(finding(self, o, n, &[("param", name.as_str())]));
            }
        }
        Ok(out)
    }
}
