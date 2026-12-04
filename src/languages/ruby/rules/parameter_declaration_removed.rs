//! The Ruby parameter removal rule: a callable that stops accepting a parameter it used to take.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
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
pub(crate) struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    fn category(&self) -> Category {
        Category::Removed
    }

    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} lost parameter {param}"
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
            let removed = before.removed_by(&after);
            Ok(removed
                .iter()
                .map(|name| c.finding(self, &[("param", name.as_str())]))
                .collect())
        })
    }
}
