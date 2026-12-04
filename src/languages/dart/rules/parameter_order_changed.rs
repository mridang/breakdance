//! The Dart rule that a positional parameter of a shared callable moved to another position.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A positional parameter that keeps its name and moves to another position. Calls that pass it
/// by position now bind the wrong value.
///
/// Example: `void place(int x, int y)` becomes `void place(int y, int x)`.
pub struct ParameterOrderChanged;

impl Rule for ParameterOrderChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "PARAMETER_ORDER_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a signature change.
    fn category(&self) -> Category {
        Category::Signature
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} reordered the positional parameter {detail}"
    }

    /// Reports every old positional parameter that keeps its name at another position.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .flat_map(|q| {
                facts
                    .old
                    .params_of(q)
                    .iter()
                    .filter(|o| o.is_positional())
                    .flat_map(|o| {
                        facts
                            .new
                            .params_of(q)
                            .iter()
                            .filter(|n| n.is_positional() && n.name == o.name && n.pos != o.pos)
                            .map(|_| facts.hit_at_new(q, o.name.as_str()))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
