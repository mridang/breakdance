//! The Dart rule that a shared class became abstract.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A shared class that becomes abstract, so `ClassName()` stops compiling for code that constructs
/// it.
///
/// Example: `class Cache {}` becomes `abstract class Cache {}`. `Cache()` no longer compiles.
pub struct ClassAbstractAdded;

impl Rule for ClassAbstractAdded {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "CLASS_ABSTRACT_ADDED"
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
        "public {symbol} became abstract"
    }

    /// Reports every shared class that is abstract in the new snapshot only.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter(|q| {
                facts.new.kind(q) == Some(SymbolKind::Class)
                    && facts.new.has_mod(q, "abstract")
                    && !facts.old.has_mod(q, "abstract")
            })
            .map(|q| facts.hit_at_new(q, "abstract"))
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
