//! The Dart rule that a shared writable field became a getter-only property.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A writable field that becomes a getter-only property, so code that assigns to it stops
/// compiling. A setter declared next to the getter, as its own `name=` symbol, keeps the property
/// writable. A final or const field was never writable and is not reported.
///
/// Example: `int count = 0;` becomes `int get count => _count;`. Any `obj.count = 1` stops
/// compiling.
pub struct FieldKindChanged;

impl Rule for FieldKindChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "FIELD_KIND_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a kind change.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public field {symbol} became a read-only property"
    }

    /// Reports every shared writable field that is a getter-only property without a setter.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter(|q| {
                facts.old.kind(q) == Some(SymbolKind::Field)
                    && facts.new.kind(q) == Some(SymbolKind::Property)
                    && !facts.old.has_mod(q, "final")
                    && !facts.old.has_mod(q, "const")
                    && !facts.new.has_mod(q, "set")
                    && !facts.new.syms.contains_key(&format!("{q}="))
            })
            .map(|q| facts.hit_at_new(q, "field -> read-only property"))
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
