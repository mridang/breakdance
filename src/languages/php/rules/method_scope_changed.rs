//! The PHP rule METHOD_SCOPE_CHANGED: A method switches between static and instance.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A method switches between static and instance.
///
/// Example: `public function make()` becomes `public static function make()`.
///
/// Breaks users who call it as `$obj->make()` or as `Cls::make()`, whichever form stopped working.
///
/// Exceptions: none.
pub struct MethodScopeChanged;

impl Rule for MethodScopeChanged {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "METHOD_SCOPE_CHANGED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Modifier
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "method {symbol} changed scope: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| c.scope_changed(SymbolKind::Method)))
    }
}
