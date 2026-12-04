//! The PHP rule METHOD_VISIBILITY_NARROWED: A method becomes less visible: public to protected or
//! private, or protected to private.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A method becomes less visible: public to protected or private, or protected to private.
///
/// Example: `public function run()` becomes `protected function run()`.
///
/// Breaks users who call the method from outside the class.
///
/// Exceptions: protected to private is not reported when the owning class is final.
pub struct MethodVisibilityNarrowed;

impl Rule for MethodVisibilityNarrowed {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "METHOD_VISIBILITY_NARROWED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Narrowed
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "method {symbol} visibility reduced: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(
            Comparison::load(conn, pair)?
                .judge(self, |c| c.visibility_narrowed(SymbolKind::Method)),
        )
    }
}
