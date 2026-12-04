//! Breakage rule `TRAIT_SUPERTRAIT_REMOVED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public trait lost a supertrait it had.
///
/// Example: `pub trait Shape: Debug` becomes `pub trait Shape`.
///
/// Why it breaks: code that relied on the bound, such as calling `Debug` methods on a `dyn Shape`,
/// stops compiling.
///
/// Exceptions: supertraits still listed in the new snapshot, matched by last path segment.
pub struct TraitSupertraitRemoved;

impl Rule for TraitSupertraitRemoved {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_SUPERTRAIT_REMOVED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Supertype
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public trait {symbol} lost supertrait {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change.pairs(&["trait"]).into_iter().flat_map(|p| {
            p.removed_relations("extends")
                .into_iter()
                .map(move |t| p.hit(t.text()))
        });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
