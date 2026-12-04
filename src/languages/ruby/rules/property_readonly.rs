//! The Ruby property rule: a public property that becomes read-only.

use super::finding::finding;
use super::symbols::{matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public property that loses its writer and becomes read-only.
///
/// Example: old `attr_accessor :name`, new `attr_reader :name` reports `public Property Client#name
/// became read-only`.
///
/// It breaks users because assignments such as `client.name = value` raise `NoMethodError`.
/// Exceptions: a property that was already read-only, or that gains a writer, is not reported.
pub(crate) struct PropertyBecameReadonly;

/// True when the symbol carries the readonly modifier.
pub(crate) fn readonly(conn: &Connection, symbol_id: i64) -> Result<bool> {
    Ok(schema::modifiers_of(conn, symbol_id)?
        .iter()
        .any(|m| m.modifier == Some(Modifier::Readonly)))
}

impl Rule for PropertyBecameReadonly {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PROPERTY_BECAME_READONLY"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} became read-only"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
                continue;
            }
            if !readonly(conn, o.id)? && readonly(conn, n.id)? {
                out.push(finding(self, o, n, &[]));
            }
        }
        Ok(out)
    }
}
