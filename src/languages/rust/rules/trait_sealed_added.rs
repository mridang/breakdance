//! Breakage rule `TRAIT_SEALED_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public trait gained a supertrait written as a crate path whose name the new snapshot does not
/// define, so only the crate itself can implement the trait.
///
/// Example: `pub trait Api: private::Sealed {}` is added to a trait with no supertrait.
///
/// Why it breaks: downstream crates can no longer implement the trait.
///
/// Exceptions: std, core and alloc paths, supertraits the old trait already had, and names the new
/// snapshot defines. Private-in-public traits such as `Sealed` are not emitted by the adapter.
pub struct TraitSealedAdded;

impl Rule for TraitSealedAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_SEALED_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public trait {symbol} became sealed by supertrait {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let new = change.new();
        let hits = change.pairs(&["trait"]).into_iter().flat_map(|p| {
            p.added_relations("extends")
                .into_iter()
                .filter(move |t| t.is_crate_path() && !new.has_name(t.name()))
                .map(move |t| p.hit(t.text()))
        });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
