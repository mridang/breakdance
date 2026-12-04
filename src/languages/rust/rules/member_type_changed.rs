//! Breakage rule `MEMBER_TYPE_CHANGED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// A public field, constant or static changed its written type.
///
/// Example: `pub count: u32` becomes `pub count: u64`.
///
/// Why it breaks: reads and writes that used the old type no longer type-check.
///
/// Exceptions: changes where either snapshot records no written type.
pub struct MemberTypeChanged;

impl Rule for MemberTypeChanged {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "MEMBER_TYPE_CHANGED"
    }

    /// How serious a finding of this rule is.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category the rule's findings belong to.
    fn category(&self) -> Category {
        Category::Type
    }

    /// The message template; `{symbol}` and `{detail}` are filled in per finding.
    fn message(&self) -> &'static str {
        "public {symbol} changed type: {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["field", "constant", "variable"])
            .into_iter()
            .filter_map(|p| p.type_transition().map(|t| p.hit(t.describe())));
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
