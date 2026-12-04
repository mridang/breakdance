//! The Ruby parameter type rule: a parameter whose declared type text changes.

use super::finding::finding;
use super::param_types::changed_types;
use super::symbols::{callable, matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter whose declared type text changes between the two sides.
///
/// Example: RBS `(String name)` becoming `(Integer name)` reports `parameter name changed type from
/// String to Integer`.
///
/// It breaks users because a caller that passes the old type no longer matches the signature.
/// Exceptions: positional parameters are compared by position only when the count is the same,
/// keywords by name, and an unchanged text is not reported.
pub(crate) struct ParameterTypeChanged;

impl Rule for ParameterTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PARAMETER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} changed type from {from} to {to}"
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
            for (name, from, to) in changed_types(conn, &before, &after)? {
                out.push(finding(
                    self,
                    o,
                    n,
                    &[
                        ("param", name.as_str()),
                        ("from", from.as_str()),
                        ("to", to.as_str()),
                    ],
                ));
            }
        }
        Ok(out)
    }
}
