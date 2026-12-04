//! The Ruby required-parameter rule: a callable that gains a required positional or keyword
//! parameter.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a method that gains a required positional or keyword parameter.
///
/// Example: old `def run(a)`, new `def run(a, b)` reports `public Method Client#run gained required
/// parameter b`.
///
/// It breaks users because every existing call that omits the new parameter raises `ArgumentError`.
/// Exceptions: optional parameters are not reported.
pub(crate) struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    fn category(&self) -> Category {
        Category::Added
    }

    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} gained required parameter {param}"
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
            let added = before.added_required_by(&after);
            Ok(added
                .iter()
                .map(|name| c.finding(self, &[("param", name.as_str())]))
                .collect())
        })
    }
}
