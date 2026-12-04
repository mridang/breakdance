//! The Ruby parameter type rule: a parameter whose declared type text changes.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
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
    fn category(&self) -> Category {
        Category::Type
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
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            if !c.old.is_callable() {
                return Ok(Vec::new());
            }
            let before = c.old.parameters(conn)?;
            let after = c.new.parameters(conn)?;
            let changed = before.type_changes(conn, &after)?;
            Ok(changed
                .iter()
                .map(|(name, from, to)| {
                    c.finding(
                        self,
                        &[
                            ("param", name.as_str()),
                            ("from", from.as_str()),
                            ("to", to.as_str()),
                        ],
                    )
                })
                .collect())
        })
    }
}
