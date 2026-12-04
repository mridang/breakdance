//! The Dart rule that the written default of an optional parameter of a shared callable changed.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// An optional parameter that keeps its name and had a default value, and now has a different
/// default. Callers that relied on the old default get another value.
///
/// Example: `void retry({int attempts = 3})` becomes `void retry({int attempts = 5})`.
pub struct ParameterDefaultChanged;

impl Rule for ParameterDefaultChanged {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "PARAMETER_DEFAULT_CHANGED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a value change.
    fn category(&self) -> Category {
        Category::Value
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} changed the default of parameter {detail}"
    }

    /// Reports every parameter with a default on both sides whose default text differs.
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
                                o.name == n.name
                                    && o.has_default()
                                    && n.has_default()
                                    && o.default != n.default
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
