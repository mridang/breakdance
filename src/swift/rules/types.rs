//! The type rules: the written type of a property or alias, and the return type of a callable.

use super::helpers::{finding, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// TYPE_CHANGED catches a public symbol with no signature whose written type changes.
///
/// Old: `public typealias Handler = (Int) -> Void`. New: `public typealias Handler = (String) -> Void`.
/// Code that passes a value of the old type fails to compile against the new one.
///
/// It breaks users because the type a property, alias or constant promises is part of its contract.
/// Exceptions: a symbol with a signature is not compared here, and a symbol that gains or loses its
/// type entirely is not reported, since it is not a change between two written types.
pub struct TypeChanged;

impl Rule for TypeChanged {
    fn id(&self) -> &'static str {
        "TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            let (Some(from), Some(to)) = (&before.attr, &after.attr) else {
                continue;
            };
            if from != to {
                out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("from", from), ("to", to)],
                ));
            }
        }
        Ok(out)
    }
}

/// RETURN_CHANGED_TYPE catches a public callable whose return type changes or disappears.
///
/// Old: `public func count() -> Int`. New: `public func count() -> Int64`, or no return type at all.
/// Code that uses the result as an `Int` stops compiling.
///
/// It breaks users because callers depend on the type they receive. Exceptions: a callable that had
/// no return type on the old side is not reported when the new side adds one.
pub struct ReturnChangedType;

impl Rule for ReturnChangedType {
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
