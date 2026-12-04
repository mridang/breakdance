//! The read-only rule: a public variable becomes a constant, so assignments to it stop compiling.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// PROPERTY_READONLY_ADDED catches a public `var` that becomes `let`.
///
/// Old: `public var count: Int`. New: `public let count: Int`. An assignment such as `obj.count =
/// 1` stops compiling.
///
/// It breaks users because the property can no longer be written to. Exceptions: the change is
/// detected by the
/// gain of `let` on a property or variable, so a `var` that stays `var` is not reported.
pub struct PropertyReadonlyAdded;

impl Rule for PropertyReadonlyAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "PROPERTY_READONLY_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became read-only"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter(|c| {
                (c.old().is_kind(SymbolKind::Property) || c.old().is_kind(SymbolKind::Variable))
                    && (c.new().is_kind(SymbolKind::Property)
                        || c.new().is_kind(SymbolKind::Constant))
                    && c.gained_modifier("let")
            })
            .map(|c| {
                c.new()
                    .finding(self, &[("symbol", &c.new().qualified_name)])
            })
            .collect())
    }
}
