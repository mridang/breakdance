//! Breakage rule `VARIANT_DEPRECATION_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// An enum variant was newly marked `#[deprecated]`. Reported for review.
///
/// Example: `#[deprecated]` is added to `Repr::A`.
///
/// Why review: matches on the variant get warnings and must migrate.
///
/// Exceptions: variants that were already deprecated.
pub struct VariantDeprecationAdded;

impl Rule for VariantDeprecationAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "VARIANT_DEPRECATION_ADDED"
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
        "public enum variant {symbol} was marked deprecated"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .newly_deprecated(&["enum_case"])
            .into_iter()
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
