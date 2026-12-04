//! Breakage rule `TRAIT_DYN_REMOVED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public trait stopped being dyn compatible: `ext.dyn_compatible` went from true to false.
///
/// Example: a method gained a generic parameter, so `dyn Shape` no longer compiles.
///
/// Why it breaks: every `Box<dyn Shape>` or `&dyn Shape` in downstream code stops compiling.
///
/// Exceptions: traits that were not dyn compatible in the old snapshot.
pub struct TraitDynRemoved;

impl Rule for TraitDynRemoved {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_DYN_REMOVED"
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
        "public trait {symbol} is {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["trait"])
            .into_iter()
            .filter(|p| p.lost_dyn_compatibility())
            .map(|p| p.hit("no longer dyn compatible"));
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
