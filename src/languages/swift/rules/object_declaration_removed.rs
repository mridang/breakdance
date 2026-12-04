//! The removal rule: a public symbol of the old snapshot that is no longer public API.

use super::helpers::{finding, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// OBJECT_DECLARATION_REMOVED catches a public symbol that is gone, or no longer public API, in the new
/// snapshot.
///
/// Old: `public func load()` in a public struct. New: the function is deleted, or its struct is
/// `internal`.
/// Callers that use `load()` from outside the module stop compiling.
///
/// It breaks users because every reference from outside the module fails to resolve. Narrowing
/// access
/// to `internal` or lower counts as a removal, since the public API loses the symbol. Exceptions: a
/// symbol inside a type that is not public API was never public API, so it is never reported.
pub struct ObjectDeclarationRemoved;

impl Rule for ObjectDeclarationRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "OBJECT_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(old
            .values()
            .filter(|before| !new.contains_key(&before.qualified_name))
            .map(|before| {
                finding(
                    self,
                    before,
                    &[("kind", &before.kind), ("symbol", &before.qualified_name)],
                )
            })
            .collect())
    }
}
