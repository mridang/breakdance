//! The breakage rule for an API symbol that keeps its name but changes its kind.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an API symbol that keeps its qualified name but changes its kind word.
///
/// Old: `public class Client`. New: `public interface Client`.
///
/// Why it breaks users: code that instantiates the type, inherits from it or uses it in the
/// other role no longer compiles.
///
/// Exceptions: a symbol whose kind word is the same on both sides, and symbols that are not API.
pub struct ObjectKindChanged;

impl Rule for ObjectKindChanged {
    fn id(&self) -> &'static str {
        "OBJECT_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Kind
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed kind to {new_kind}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.kind_changed())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
