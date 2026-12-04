//! The Dart rule that a shared type no longer declares a supertype it declared before.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A supertype the old snapshot declares for a public type that the new snapshot no longer
/// declares, matched by its written text.
///
/// Example: `class Cart extends Base` becomes `class Cart`. Code that relies on `Cart` being a
/// `Base` stops compiling. Adding a supertype is not reported, because it cannot break a caller.
pub struct TypeSupertypeRemoved;

impl Rule for TypeSupertypeRemoved {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "TYPE_SUPERTYPE_REMOVED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a supertype change.
    fn category(&self) -> Category {
        Category::Supertype
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} no longer has the supertype {detail}"
    }

    /// Reports every old supertype of a shared public type that the new snapshot lacks.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .flat_map(|q| {
                let new = facts.new.supers_of(q);
                facts
                    .old
                    .supers_of(q)
                    .iter()
                    .filter(|t| !new.contains(t))
                    .map(|t| facts.hit_at_new(q, t.as_str()))
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
