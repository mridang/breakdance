//! The `Compare` trait: a rule declares its spec and the hits it finds, and the core does the rest.

use super::change::Change;
use super::hit::Hit;
use super::spec::RuleSpec;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::taxonomy::Code;
use anyhow::Result;
use rusqlite::Connection;

/// A rule that compares the two snapshots of a pair. It declares its spec and the hits it finds;
/// every `Compare` is a `Rule`, which loads the change, runs the comparison, places each hit at
/// the nearest location that still exists and builds the findings.
pub(crate) trait Compare {
    /// The id, severity, category and message template the rule reports under.
    const SPEC: RuleSpec;

    /// The hits the rule finds when it compares the old and the new side of a change.
    fn hits(change: &Change) -> Vec<Hit>;
}

impl<C: Compare> Rule for C {
    fn id(&self) -> &'static str {
        C::SPEC.id
    }

    fn severity(&self) -> Severity {
        C::SPEC.severity
    }

    fn category(&self) -> Category {
        C::SPEC.category
    }

    fn message(&self) -> &'static str {
        C::SPEC.message
    }

    fn codes(&self) -> &'static [Code] {
        C::SPEC.codes
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(C::hits(&change)
            .into_iter()
            .map(|hit| hit.placed(&change).into_finding(&C::SPEC))
            .collect())
    }
}
