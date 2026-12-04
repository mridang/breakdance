//! The Dart rule that an optional parameter of a shared callable became required.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// An optional parameter that keeps its position and name and becomes required. Callers that
/// omitted it stop compiling.
///
/// Example: `void log({String? tag})` becomes `void log({required String tag})`.
pub struct ParameterRequiredChanged;

impl Rule for ParameterRequiredChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_CHANGED"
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
        "public {symbol} made the parameter {detail} required"
    }

    /// Reports every parameter that was optional and is now required, at the same position.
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
                            .filter(move |n| {
                                o.pos == n.pos && o.name == n.name && o.optional && !n.optional
                            })
                            .map(|n| facts.hit_at_new(q, n.name.as_str()))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
