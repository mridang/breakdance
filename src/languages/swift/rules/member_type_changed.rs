//! The type rules: the written type of a property or alias, and the return type of a callable.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_TYPE_CHANGED catches a public symbol with no signature whose written type changes.
///
/// Old: `public typealias Handler = (Int) -> Void`. New: `public typealias Handler = (String) ->
/// Void`.
/// Code that passes a value of the old type fails to compile against the new one.
///
/// It breaks users because the type a property, alias or constant promises is part of its contract.
/// Exceptions: a symbol with a signature is not compared here, and a symbol that gains or loses its
/// type entirely is not reported, since it is not a change between two written types.
pub struct MemberTypeChanged;

impl Rule for MemberTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Type
    }

    fn id(&self) -> &'static str {
        "MEMBER_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its type from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter_map(|c| {
                let (from, to) = (c.old().attr.as_ref()?, c.new().attr.as_ref()?);
                (from != to).then(|| {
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
