//! Breakage rule `TRAIT_CONSTANT_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// An associated constant without a default value was added to a public trait.
///
/// Example: `const ID: u32;` is added to `pub trait Shape`.
///
/// Why it breaks: every implementor must define the constant.
///
/// Exceptions: constants with a value, and constants the old trait already had.
pub struct TraitConstantAdded;

impl Rule for TraitConstantAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_CONSTANT_ADDED"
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
        "public trait {symbol} gained associated constant {detail} without a default"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .added_members(&["trait"])
            .into_iter()
            .filter(|m| m.symbol.kind() == "constant" && m.symbol.value().is_none())
            .map(|m| m.hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
