//! The breakage rule for an API symbol that becomes sealed.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches an API symbol that becomes `sealed`.
///
/// Old: `public class Client`. New: `public sealed class Client`.
///
/// Why it breaks users: any subclass of `Client` no longer compiles.
///
/// Exceptions: symbols that were already sealed, and symbols that were not API on the old side.
pub struct ObjectSealedAdded;

impl Rule for ObjectSealedAdded {
    fn id(&self) -> &'static str {
        "OBJECT_SEALED_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became sealed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.became("sealed"))
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
