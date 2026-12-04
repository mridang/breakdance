//! Breakage rule `TYPE_DEPRECATION_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public struct, enum, union or type alias was newly marked `#[deprecated]`.
/// Reported for review.
///
/// Example: `#[deprecated]` is added to `pub struct Old`.
///
/// Why review: downstream code gets warnings and must migrate; a person decides whether the
/// deprecation is intended.
///
/// Exceptions: types that were already deprecated.
pub struct TypeDeprecationAdded;

impl Rule for TypeDeprecationAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TYPE_DEPRECATION_ADDED"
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
        "public type {symbol} was marked deprecated"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .newly_deprecated(&["struct", "enum", "union", "type_alias"])
            .into_iter()
            .map(|s| s.named_hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
