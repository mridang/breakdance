//! The static rules: a method or property gains or loses `static`, so the way it is called changes.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_STATIC_REMOVED catches a static method or property that loses `static`.
///
/// Old: `public static func make()`. New: `public func make()`. A call such as `Type.make()` stops
/// compiling.
///
/// It breaks users because the member is no longer reachable on the type. Exceptions: a member that
/// was never
/// static, and one that stays static, is not reported.
pub struct MemberStaticRemoved;

impl Rule for MemberStaticRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "MEMBER_STATIC_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became an instance member"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter(|c| {
                c.new().is_method_or_property() && c.old().is_static() && !c.new().is_static()
            })
            .map(|c| {
                c.new()
                    .finding(self, &[("symbol", &c.new().qualified_name)])
            })
            .collect())
    }
}
