//! The Dart rule that the return type of a shared callable changed in a way callers cannot absorb.

use super::facts::{Facts, Hits, TypeChange};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A return type that is no longer accepted by the callers that read the old one. A widening
/// return is accepted, and a record type is always breaking.
///
/// Example: `int size()` becomes `String size()`. Code that uses the result as an `int` stops
/// compiling.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a type change.
    fn category(&self) -> Category {
        Category::Type
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} changed its return type {detail}"
    }

    /// Reports every shared callable whose return type changed in a way its readers cannot take.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .filter_map(|q| {
                let (ot, nt) = (facts.old.returns.get(q)?, facts.new.returns.get(q)?);
                if ot == nt || !TypeChange::new(ot, nt).breaks_readers(&facts.hier) {
                    return None;
                }
                Some(facts.hit_at_new(q, format!("{ot} -> {nt}")))
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
