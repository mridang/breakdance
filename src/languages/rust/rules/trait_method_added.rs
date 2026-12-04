//! Breakage rule `TRAIT_METHOD_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A method without a default body was added to a public trait.
///
/// Example: `fn area(&self) -> f64;` is added to `pub trait Shape`.
///
/// Why it breaks: every implementor must write the new method.
///
/// Exceptions: methods with a default body, and methods the old trait already had.
pub struct TraitMethodAdded;

impl Rule for TraitMethodAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "TRAIT_METHOD_ADDED"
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
        "public trait {symbol} gained required method {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .added_members(&["trait"])
            .into_iter()
            .filter(|m| m.symbol.is_callable() && !m.symbol.has("default"))
            .map(|m| m.hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
