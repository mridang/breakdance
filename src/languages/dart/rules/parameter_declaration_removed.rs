//! The Dart rule that a parameter of a shared public callable is gone.

use super::facts::{Facts, Hits};
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// A parameter the old callable had that the new one lost. A parameter is still present when the
/// new signature has one with its name or at its position.
///
/// Example: `void open({bool animate})` becomes `void open()`. Callers that pass `animate` stop
/// compiling.
pub struct ParameterDeclarationRemoved;

impl Rule for ParameterDeclarationRemoved {
    /// The stable id of the rule.
    fn id(&self) -> &'static str {
        "PARAMETER_DECLARATION_REMOVED"
    }

    /// Every hit is breaking.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The category of a removal.
    fn category(&self) -> Category {
        Category::Removed
    }

    /// The message template.
    fn message(&self) -> &'static str {
        "public {symbol} no longer has the parameter {detail}"
    }

    /// Reports every old parameter that the new callable has neither by name nor by position.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let facts = Facts::load(conn, pair)?;
        let hits = facts
            .shared_public()
            .into_iter()
            .flat_map(|q| {
                let new = facts.new.params_of(q);
                facts
                    .old
                    .params_of(q)
                    .iter()
                    .filter(|p| {
                        !new.iter().any(|x| x.name == p.name) && !new.iter().any(|x| x.pos == p.pos)
                    })
                    .map(|p| facts.hit_at_new(q, p.name.as_str()))
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(Hits::new(hits).into_findings(self))
    }
}
