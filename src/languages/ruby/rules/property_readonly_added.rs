//! The Ruby property rule: a public property that becomes read-only.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public property that loses its writer and becomes read-only.
///
/// Example: old `attr_accessor :name`, new `attr_reader :name` reports `public Property Client#name
/// became read-only`.
///
/// It breaks users because assignments such as `client.name = value` raise `NoMethodError`.
/// Exceptions: a property that was already read-only, or that gains a writer, is not reported.
pub(crate) struct PropertyReadonlyAdded;

impl Rule for PropertyReadonlyAdded {
    fn category(&self) -> Category {
        Category::Modifier
    }

    fn id(&self) -> &'static str {
        "PROPERTY_READONLY_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became read-only"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            if !c.old.is_property() || !c.new.is_property() {
                return Ok(Vec::new());
            }
            if !c.old.is_readonly(conn)? && c.new.is_readonly(conn)? {
                Ok(vec![c.finding(self, &[])])
            } else {
                Ok(Vec::new())
            }
        })
    }
}
