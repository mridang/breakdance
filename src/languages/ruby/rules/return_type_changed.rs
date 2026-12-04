//! The Ruby return rule: a method whose declared return type text changes.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a method whose declared return type text changes.
///
/// Example: RBS `() -> String` becoming `() -> Integer` reports `public Method Client#name changed
/// return type from String to Integer`.
///
/// It breaks users because callers that rely on the old return type no longer type-check or behave
/// the same.
/// Exceptions: a method with no declared return type on either side is not compared.
pub(crate) struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn category(&self) -> Category {
        Category::Type
    }

    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed return type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            if !c.old.is_callable() {
                return Ok(Vec::new());
            }
            let from = c.old.return_text(conn)?;
            let to = c.new.return_text(conn)?;
            Ok(match (from, to) {
                (Some(from), Some(to)) if from != to => {
                    vec![c.finding(self, &[("from", from.as_str()), ("to", to.as_str())])]
                }
                _ => Vec::new(),
            })
        })
    }
}
