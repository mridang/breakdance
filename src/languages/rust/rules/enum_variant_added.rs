//! Breakage rule `ENUM_VARIANT_ADDED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A variant was added to a public enum that is exhaustive on both sides.
///
/// Example: `enum Repr { A, B }` gains a variant `C`.
///
/// Why it breaks: a `match` on the enum without a wildcard arm no longer covers every variant.
///
/// Exceptions: enums marked `non_exhaustive` on either side, and enums whose old snapshot omitted
/// variants.
pub struct EnumVariantAdded;

impl Rule for EnumVariantAdded {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "ENUM_VARIANT_ADDED"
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
        "public enum {symbol} gained variant {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .added_members(&["enum"])
            .into_iter()
            .filter(|m| {
                m.symbol.kind() == "enum_case"
                    && !m.container.old.is_non_exhaustive()
                    && !m.container.new.is_non_exhaustive()
                    && !m.container.old.has_stripped_variants()
            })
            .map(|m| m.hit());
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
