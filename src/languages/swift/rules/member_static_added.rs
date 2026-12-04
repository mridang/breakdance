//! The static rules: a method or property gains or loses `static`, so the way it is called changes.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_STATIC_ADDED catches an instance method or property that gains `static`.
///
/// Old: `public func make()`. New: `public static func make()`. A call such as `obj.make()` stops
/// compiling.
///
/// It breaks users because the member is called on the type, not on an instance. Exceptions:
/// `class` on a type
/// member counts as static, and a member that was already static is not reported.
pub struct MemberStaticAdded;

impl Rule for MemberStaticAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "MEMBER_STATIC_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter(|c| {
                c.new().is_method_or_property() && !c.old().is_static() && c.new().is_static()
            })
            .map(|c| {
                c.new()
                    .finding(self, &[("symbol", &c.new().qualified_name)])
            })
            .collect())
    }
}
