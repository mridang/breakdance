//! The return-type rule: the written return type of a public callable.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// RETURN_TYPE_CHANGED catches a public callable whose return type changes or disappears.
///
/// Old: `public func count() -> Int`. New: `public func count() -> Int64`, or no return type at
/// all.
/// Code that uses the result as an `Int` stops compiling.
///
/// It breaks users because callers depend on the type they receive. Exceptions: a callable that had
/// no return type on the old side is not reported when the new side adds one.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Type
    }

    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its return type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter_map(|c| {
                c.returns_change().map(|(from, to)| {
                    c.new().finding(
                        self,
                        &[
                            ("symbol", &c.new().qualified_name),
                            ("from", from),
                            ("to", to),
                        ],
                    )
                })
            })
            .collect())
    }
}
