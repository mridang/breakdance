//! The return-type rule: the written return type of a public callable.

use super::helpers::{finding, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// RETURN_CHANGED_TYPE catches a public callable whose return type changes or disappears.
///
/// Old: `public func count() -> Int`. New: `public func count() -> Int64`, or no return type at
/// all.
/// Code that uses the result as an `Int` stops compiling.
///
/// It breaks users because callers depend on the type they receive. Exceptions: a callable that had
/// no return type on the old side is not reported when the new side adds one.
pub struct ReturnChangedType;

impl Rule for ReturnChangedType {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "RETURN_CHANGED_TYPE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its return type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let (Some(from), Some(after)) = (&before.returns, new.get(name)) else {
                continue;
            };
            match &after.returns {
                Some(to) if to != from => out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("from", from), ("to", to)],
                )),
                None => out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("from", from), ("to", "(none)")],
                )),
                _ => {}
            }
        }
        Ok(out)
    }
}
