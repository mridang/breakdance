//! Breakage rule `TRAIT_SUPERTRAIT_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public trait that exists on both sides gained a supertrait.
///
/// Example: `pub trait Shape {}` becomes `pub trait Shape: Debug {}`.
///
/// Why it breaks: every implementor must now also implement the new supertrait, so existing
/// impls stop compiling.
///
/// Exceptions: a supertrait the old trait already listed, and traits new in the new snapshot.
pub struct TraitSupertraitAdded;

impl Rule for TraitSupertraitAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_SUPERTRAIT_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Added
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public trait {symbol} gained supertrait {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change.pairs(&["trait"]).into_iter().flat_map(|p| {
            p.added_relations("extends")
                .into_iter()
                .map(move |t| p.hit(t.text()))
        });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
