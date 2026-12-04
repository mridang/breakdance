//! The Dart rule that a shared class became final.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A shared class that gains `final`, so code outside its library can no longer extend or
/// implement it.
///
/// Example: `class Shape {}` becomes `final class Shape {}`. A `class Circle extends Shape` in
/// another package stops compiling.
pub struct ClassFinalAdded;

impl Rule for ClassFinalAdded {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "CLASS_FINAL_ADDED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a modifier change.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} became final"
    }

    /// Reports every shared class that is final in the new snapshot only.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter(|q| {
                facts.new.kind(q) == Some(SymbolKind::Class)
                    && facts.new.has_mod(q, "final")
                    && !facts.old.has_mod(q, "final")
            })
            .map(|q| facts.hit_at_new(q, "final"))
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
