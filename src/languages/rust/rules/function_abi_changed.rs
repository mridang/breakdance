//! Breakage rule `FUNCTION_ABI_CHANGED`.

use anyhow::Result;
use rusqlite::Connection;

use super::facts::Change;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};

/// The extern ABI of a public function or method changed: an `extern` word was added or removed.
///
/// Example: `pub fn f()` becomes `pub extern "C" fn f()`.
///
/// Why it breaks: callers that use the old calling convention break, and function pointers no
/// longer match.
///
/// Exceptions: changes to other modifiers, which other rules report.
pub struct FunctionAbiChanged;

impl Rule for FunctionAbiChanged {
    /// The stable rule id.
    fn id(&self) -> &'static str {
        "FUNCTION_ABI_CHANGED"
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
        "public function {symbol} changed ABI: {detail}"
    }

    /// Compares the two snapshots and returns one finding per change the rule catches.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs(&["function", "method"])
            .into_iter()
            .flat_map(|p| {
                p.changed_abi_words()
                    .into_iter()
                    .map(move |word| p.hit(word))
            });
        Ok(hits.map(|hit| hit.finding(self)).collect())
    }
}
