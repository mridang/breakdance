//! Breakage rule `TRAIT_DEPRECATION_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public trait was newly marked `#[deprecated]`. Reported for review.
///
/// Example: `#[deprecated]` is added to `pub trait Old`.
///
/// Why review: implementors and users get warnings and must migrate.
///
/// Exceptions: traits that were already deprecated.
pub struct TraitDeprecationAdded;

impl Rule for TraitDeprecationAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_DEPRECATION_ADDED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Review
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Deprecated
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public trait {symbol} was marked deprecated"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .newly_deprecated(&["trait"])
            .into_iter()
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
