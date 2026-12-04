//! The Ruby parameter kind rule: a parameter whose kind changes, such as positional to keyword.

use super::finding::finding;
use super::params::same_name;
use super::symbols::{callable, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter whose kind changes, such as positional to keyword.
///
/// Example: old `def run(retries)`, new `def run(retries:)` reports `public Method Client#run
/// parameter retries changed from positional_or_keyword to keyword_only`.
///
/// It breaks users because positional calls no longer bind the parameter by position.
/// Exceptions: parameters of the same kind are not reported, and a parameter is matched by name.
pub(crate) struct ParameterChangedKind;

impl Rule for ParameterChangedKind {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_CHANGED_KIND"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} changed from {from} to {to}"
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
                if let (Some(from), Some(to)) = (p.param_kind, q.param_kind) {
                    if from != to {
                        out.push(finding(
                            self,
                            o,
                            n,
                            &[
                                ("param", p.name.as_str()),
                                ("from", from.as_str()),
                                ("to", to.as_str()),
                            ],
                        ));
                    }
                }
            }
        }
        Ok(out)
    }
}
