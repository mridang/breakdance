//! The visibility rule: a public symbol drops `open`, so it can no longer be overridden outside the
//! module.

use super::facts::Sides;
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
/// dropping `open` to `internal` or lower is a removal, so OBJECT_DECLARATION_REMOVED reports it instead.
pub struct ObjectVisibilityNarrowed;

impl Rule for ObjectVisibilityNarrowed {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Narrowed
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
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter(|c| c.old().is_open() && !c.new().is_open())
            .map(|c| {
                c.new().finding(
                    self,
                    &[("kind", &c.new().kind), ("symbol", &c.new().qualified_name)],
                )
            })
            .collect())
    }
}
