//! The Ruby required rule: an optional parameter that becomes required.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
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
pub(crate) struct ParameterRequiredChanged;

impl Rule for ParameterRequiredChanged {
    fn category(&self) -> Category {
        Category::Modifier
    }

    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} parameter {param} became required"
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
                .filter(|p| p.old.optional && !p.new.optional)
                .map(|p| c.finding(self, &[("param", p.old.name.as_str())]))
                .collect())
        })
    }
}
