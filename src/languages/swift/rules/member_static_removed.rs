//! The static rules: a method or property gains or loses `static`, so the way it is called changes.

use super::facts::{is_static, kind_is};
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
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
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(after, SymbolKind::Method) || kind_is(after, SymbolKind::Property))
                    && is_static(before)
                    && !is_static(after)
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}
