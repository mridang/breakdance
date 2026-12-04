//! The finality rules: a public class or member gains `final`, so it can no longer be subclassed or
//! overridden.

use super::facts::{gained, kind_is};
use super::helpers::{finding, pairs, sides};
use super::public::Public;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// Whether the old side was `open`, so that clients outside the module could subclass or override
/// it.
fn was_open(before: &Public) -> bool {
    before.modifiers.contains("open")
}

/// CLASS_BECAME_FINAL catches a public class that gains `final`.
///
/// Old: `open class Base`. New: `final class Base`. A subclass of `Base` in another module stops
/// compiling.
///
/// It breaks users because every subclass of the class is now rejected. Exceptions: only an `open`
/// class can be subclassed outside its module, so a public class that was not `open` is not
/// reported; a class that was already `final`, or that gains another modifier only, is not reported
/// either.
pub struct ClassBecameFinal;

impl Rule for ClassBecameFinal {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "CLASS_BECAME_FINAL"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                kind_is(after, SymbolKind::Class)
                    && was_open(before)
                    && gained(before, after, "final")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// MEMBER_BECAME_FINAL catches a public method or property that gains `final`.
///
/// Old: `open func render()`. New: `final func render()`. A subclass that overrides `render()`
/// stops compiling.
///
/// It breaks users because the member can no longer be overridden. Exceptions: only an `open`
/// member can be overridden outside its module, so a public member that was not `open` is not
/// reported; only methods and properties are compared, and a member that was already `final` is not
/// reported.
pub struct MemberBecameFinal;

impl Rule for MemberBecameFinal {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "MEMBER_BECAME_FINAL"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(after, SymbolKind::Method) || kind_is(after, SymbolKind::Property))
                    && was_open(before)
                    && gained(before, after, "final")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}
