//! The breakage rule for an API member that becomes abstract.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an API member that becomes `abstract`, so every subclass must now implement it.
///
/// Old: `public virtual void Fetch() {}`. New: `public abstract void Fetch();`.
///
/// Why it breaks users: each existing subclass that does not implement `Fetch` no longer
/// compiles.
///
/// Exceptions: members that were already abstract, and members that were not API on the old side.
pub struct ObjectAbstractAdded;

impl Rule for ObjectAbstractAdded {
    fn id(&self) -> &'static str {
        "OBJECT_ABSTRACT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became abstract"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.became("abstract"))
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
