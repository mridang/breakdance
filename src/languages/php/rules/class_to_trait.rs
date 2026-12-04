//! The PHP rule CLASS_TO_TRAIT: A class changes kind and becomes a trait under the same name.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A class changes kind and becomes a trait under the same name.
///
/// Example: `class Repo` is redeclared as `trait Repo`.
///
/// Breaks users because `new Repo()` and `extends Repo` no longer compile.
///
/// Exceptions: none; the reported kind is the new one.
pub struct ClassToTrait;

impl Rule for ClassToTrait {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "CLASS_TO_TRAIT"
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
        "class {symbol} became a {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?.judge(self, |c| {
            c.changed_kind(SymbolKind::Class, SymbolKind::Trait)
        }))
    }
}
