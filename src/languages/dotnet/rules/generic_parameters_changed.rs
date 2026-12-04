//! The review rule for a symbol whose type parameter names or count change.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Flags a symbol whose type parameter names or count change.
///
/// Old: `public class Box<T>`. New: `public class Box<TItem>`.
///
/// Why it needs review: a rename alone is harmless to callers, while an added or removed type
/// parameter changes how the type is written and may break every use.
///
/// Exceptions: symbols whose type parameter names are the same on both sides.
pub struct GenericParametersChanged;

impl Rule for GenericParametersChanged {
    fn id(&self) -> &'static str {
        "GENERIC_PARAMETERS_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Review
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed its type parameters"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits = change
            .pairs()
            .into_iter()
            .filter_map(|pairing| pairing.type_parameters_changed())
            .collect();
        Ok(Hit::findings(hits, self))
    }
}
