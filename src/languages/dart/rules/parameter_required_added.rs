//! The Dart rule that a shared callable gained a new required parameter.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A required parameter in the new callable that no old parameter has by name. Callers written
/// against the old signature do not pass it.
///
/// Example: `void send(String text)` becomes `void send(String text, {required int priority})`.
/// Callers stop compiling until they pass `priority`. An optional new parameter is not reported.
pub struct ParameterRequiredAdded;

impl Rule for ParameterRequiredAdded {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "PARAMETER_REQUIRED_ADDED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of an addition.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} gained the required parameter {detail}"
    }

    /// Reports every new required parameter that no old parameter has by name.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .flat_map(|q| {
                let old = facts.old.params_of(q);
                facts
                    .new
                    .params_of(q)
                    .iter()
                    .filter(|p| !p.optional && !old.iter().any(|x| x.name == p.name))
                    .map(|p| facts.hit_at_new(q, p.name.as_str()))
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
