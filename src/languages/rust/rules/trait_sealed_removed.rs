//! Breakage rule `TRAIT_SEALED_REMOVED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public trait lost a crate-path supertrait whose name the old snapshot does not define.
/// Reported for review.
///
/// Example: `pub trait Api: private::Sealed {}` becomes `pub trait Api {}`.
///
/// Why review: downstream crates may now implement the trait, which can conflict with future
/// additions.
///
/// Exceptions: supertraits still listed in the new snapshot, and non-crate paths.
pub struct TraitSealedRemoved;

impl Rule for TraitSealedRemoved {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_SEALED_REMOVED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public trait {symbol} lost sealing supertrait {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let old = change.old();
        let hits = change.pairs(&["trait"]).into_iter().flat_map(|p| {
            p.removed_relations("extends")
                .into_iter()
                .filter(move |t| t.is_crate_path() && !old.has_name(t.name()))
                .map(move |t| p.hit(t.text()))
        });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
