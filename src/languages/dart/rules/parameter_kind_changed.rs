//! The Dart rule that a parameter of a shared callable changed between positional and named.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A parameter that keeps its position and name but switches between positional and named. Calls
/// written for the old form no longer bind it.
///
/// Example: `void move(int x)` becomes `void move({int x})`. Callers that pass `x` positionally
/// stop compiling.
pub struct ParameterKindChanged;

impl Rule for ParameterKindChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "PARAMETER_KIND_CHANGED"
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
        "public {symbol} changed the kind of parameter {detail}"
    }

    /// Reports every parameter whose kind differs at the same position and name.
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
                    .flat_map(|o| {
                        facts
                            .new
                            .params_of(q)
                            .iter()
                            .filter(move |n| o.pos == n.pos && o.name == n.name && o.kind != n.kind)
                            .map(|n| {
                                let detail = format!("{}: {} -> {}", n.name, o.kind, n.kind);
                                facts.hit_at_new(q, detail)
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
