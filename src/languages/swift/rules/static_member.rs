//! The static rules: a method or property gains or loses `static`, so the way it is called changes.

use super::facts::{is_static, kind_is};
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_BECAME_STATIC catches an instance method or property that gains `static`.
///
/// Old: `public func make()`. New: `public static func make()`. A call such as `obj.make()` stops
/// compiling.
///
/// It breaks users because the member is called on the type, not on an instance. Exceptions:
/// `class` on a type
/// member counts as static, and a member that was already static is not reported.
pub struct MemberBecameStatic;

impl Rule for MemberBecameStatic {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "MEMBER_BECAME_STATIC"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(after, SymbolKind::Method) || kind_is(after, SymbolKind::Property))
                    && !is_static(before)
                    && is_static(after)
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// MEMBER_BECAME_INSTANCE catches a static method or property that loses `static`.
///
/// Old: `public static func make()`. New: `public func make()`. A call such as `Type.make()` stops
/// compiling.
///
/// It breaks users because the member is no longer reachable on the type. Exceptions: a member that
/// was never
/// static, and one that stays static, is not reported.
pub struct MemberBecameInstance;

impl Rule for MemberBecameInstance {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "MEMBER_BECAME_INSTANCE"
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
