//! The Ruby parameter kind rule: a parameter whose kind changes, such as positional to keyword.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a parameter whose kind changes, such as positional to keyword.
///
/// Example: old `def run(retries)`, new `def run(retries:)` reports `public Method Client#run
/// parameter retries changed from positional_or_keyword to keyword_only`.
///
/// It breaks users because positional calls no longer bind the parameter by position.
/// Exceptions: parameters of the same kind are not reported, and a parameter is matched by name.
pub(crate) struct ParameterKindChanged;

impl Rule for ParameterKindChanged {
    fn category(&self) -> Category {
        Category::Signature
    }

    fn id(&self) -> &'static str {
        "PARAMETER_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} changed from {from} to {to}"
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
            let pairs = before.paired_by_name(&after);
            Ok(pairs
                .iter()
                .filter_map(|p| match (p.old.param_kind, p.new.param_kind) {
                    (Some(from), Some(to)) if from != to => Some(c.finding(
                        self,
                        &[
                            ("param", p.old.name.as_str()),
                            ("from", from.as_str()),
                            ("to", to.as_str()),
                        ],
                    )),
                    _ => None,
                })
                .collect())
        })
    }
}
