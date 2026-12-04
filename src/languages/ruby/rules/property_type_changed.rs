//! The Ruby property type rule: a property whose declared type text changes.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a property whose declared type text changes.
///
/// Example: RBS `attr_accessor name: String` becoming `attr_accessor name: Integer` reports `public
/// Property Client#name changed type from String to Integer`.
///
/// It breaks users because readers and writers of the property see a different type.
/// Exceptions: a property without a declared type on either side is not compared.
pub(crate) struct PropertyTypeChanged;

impl Rule for PropertyTypeChanged {
    fn category(&self) -> Category {
        Category::Type
    }

    fn id(&self) -> &'static str {
        "PROPERTY_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            if !c.old.is_property() || !c.new.is_property() {
                return Ok(Vec::new());
            }
            let from = c.old.type_text(conn)?;
            let to = c.new.type_text(conn)?;
            Ok(match (from, to) {
                (Some(from), Some(to)) if from != to => {
                    vec![c.finding(self, &[("from", from.as_str()), ("to", to.as_str())])]
                }
                _ => Vec::new(),
            })
        })
    }
}
