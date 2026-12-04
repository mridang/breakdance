//! The read-only rule: a public variable becomes a constant, so assignments to it stop compiling.

use super::facts::{gained, kind_is};
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// PROPERTY_BECAME_READONLY catches a public `var` that becomes `let`.
///
/// Old: `public var count: Int`. New: `public let count: Int`. An assignment such as `obj.count =
/// 1` stops compiling.
///
/// It breaks users because the property can no longer be written to. Exceptions: the change is
/// detected by the
/// gain of `let` on a property or variable, so a `var` that stays `var` is not reported.
pub struct PropertyBecameReadonly;

impl Rule for PropertyBecameReadonly {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "PROPERTY_BECAME_READONLY"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became read-only"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                (kind_is(before, SymbolKind::Property) || kind_is(before, SymbolKind::Variable))
                    && (kind_is(after, SymbolKind::Property)
                        || kind_is(after, SymbolKind::Constant))
                    && gained(before, after, "let")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}
