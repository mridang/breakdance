//! The finality rules: a public class or member gains `final`, so it can no longer be subclassed or overridden.

use super::facts::{gained, kind_is};
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// CLASS_BECAME_FINAL catches a public class that gains `final`.
///
/// Old: `open class Base`. New: `final class Base`. A subclass of `Base` in another module stops compiling.
///
/// It breaks users because every subclass of the class is now rejected. Exceptions: a class that was already
/// `final`, or that gains another modifier only, is not reported; only the gain of `final` counts.
pub struct ClassBecameFinal;

impl Rule for ClassBecameFinal {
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
                kind_is(after, SymbolKind::Class) && gained(before, after, "final")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}

/// MEMBER_BECAME_FINAL catches a public method or property that gains `final`.
///
/// Old: `open func render()`. New: `final func render()`. A subclass that overrides `render()` stops compiling.
///
/// It breaks users because the member can no longer be overridden. Exceptions: only methods and properties are
/// compared; a member that was already `final` is not reported.
pub struct MemberBecameFinal;

impl Rule for MemberBecameFinal {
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
                    && gained(before, after, "final")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}
