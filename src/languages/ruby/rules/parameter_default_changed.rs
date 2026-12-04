//! The Ruby default rule: an optional parameter whose default value changes, reported for review.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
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
pub(crate) struct ParameterDefaultChanged;

impl Rule for ParameterDefaultChanged {
    fn category(&self) -> Category {
        Category::Value
    }

    fn id(&self) -> &'static str {
        "PARAMETER_DEFAULT_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} default changed from {from} to {to}"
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
                .filter(|p| {
                    p.old.optional && p.new.optional && p.old.default_text != p.new.default_text
                })
                .map(|p| {
                    let from = p.old.default_text.as_deref().unwrap_or("none");
                    let to = p.new.default_text.as_deref().unwrap_or("none");
                    c.finding(
                        self,
                        &[("param", p.old.name.as_str()), ("from", from), ("to", to)],
                    )
                })
                .collect())
        })
    }
}
