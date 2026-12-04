//! The OBJECT_DECLARATION_REMOVED rule: a public Go object is gone from the new snapshot.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public object that the old snapshot declares is no longer declared.
///
/// It catches every public symbol of the old snapshot whose qualified name the new snapshot does
/// not declare at all. Symbols that are still declared but became private are not reported here.
///
/// Example: the old snapshot has a public function `New` and the new snapshot does not. The rule
/// reports `public function example.com/lib.New was removed`.
///
/// It breaks users because any caller of the removed object stops compiling.
///
/// Exceptions: a symbol that is still declared under the same name is not removed, whatever its
/// kind, and a non-public symbol is never reported.
pub struct ObjectDeclarationRemoved;

impl Rule for ObjectDeclarationRemoved {
    fn id(&self) -> &'static str {
        "OBJECT_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Removed
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .old()
            .public_symbols()
            .filter(|symbol| !change.new().declares(symbol.qualified()))
            .map(|symbol| Hit::about(symbol, String::new()));
        Ok(hits.map(|hit| hit.into_finding(self)).collect())
    }
}
