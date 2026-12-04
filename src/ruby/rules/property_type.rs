//! The Ruby property type rule: a property whose declared type text changes.

use super::finding::finding;
use super::symbols::{matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema;
use crate::ir::vocab::SymbolKind;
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
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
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
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Property) || n.kind != Some(SymbolKind::Property) {
                continue;
            }
            if let (Some(a), Some(b)) = (o.type_id, n.type_id) {
                let from = schema::type_row(conn, a)?.text;
                let to = schema::type_row(conn, b)?.text;
                if from != to {
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("from", from.as_str()), ("to", to.as_str())],
                    ));
                }
            }
        }
        Ok(out)
    }
}
