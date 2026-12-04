//! The PHP rule CLASS_TO_INTERFACE: A class changes kind and becomes an interface under the same
//! name.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A class changes kind and becomes an interface under the same name.
///
/// Example: `class Repo` is redeclared as `interface Repo`.
///
/// Breaks users because `new Repo()` and `extends Repo` no longer compile.
///
/// Exceptions: none; the reported kind is the new one.
pub struct ClassToInterface;

impl Rule for ClassToInterface {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "CLASS_TO_INTERFACE"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Kind
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "class {symbol} became an {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| {
            c.changed_kind(SymbolKind::Class, SymbolKind::Interface)
        }))
    }
}
