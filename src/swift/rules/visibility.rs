//! The visibility rule: a public symbol drops `open`, so it can no longer be overridden outside the
//! module.

use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// OBJECT_VISIBILITY_NARROWED catches a public symbol that drops `open` and stays public.
///
/// Old: `open class Engine`. New: `public class Engine`. A subclass of `Engine` in another module
/// stops compiling.
///
/// It breaks users because clients outside the module can no longer subclass or override the
/// symbol. Exceptions:
/// dropping `open` to `internal` or lower is a removal, so OBJECT_REMOVED reports it instead.
pub struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "OBJECT_VISIBILITY_NARROWED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} narrowed from open to public"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                before.modifiers.contains("open") && !after.modifiers.contains("open")
            })
            .map(|(_, after)| {
                finding(
                    self,
                    after,
                    &[("kind", &after.kind), ("symbol", &after.qualified_name)],
                )
            })
            .collect())
    }
}
