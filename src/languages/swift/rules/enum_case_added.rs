//! The enum case rule: a public enum gains a case that the old snapshot did not have.

use super::facts::{Names, Sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// ENUM_CASE_ADDED catches a new case on a public enum that is public on both sides.
///
/// Old: `public enum Mode { case fast }`. New: `public enum Mode { case fast, slow }`. A `switch`
/// over `Mode`
/// with no `default` stops compiling, and an exhaustive client breaks at run time.
///
/// It breaks users because every exhaustive switch over the enum must now handle the new case.
/// Exceptions:
/// a case that the old snapshot already had is not reported, and an enum that is not public on both
/// sides
/// is skipped.
pub struct EnumCaseAdded;

impl Rule for EnumCaseAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Added
    }

    fn id(&self) -> &'static str {
        "ENUM_CASE_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was added as a new enum case"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        let existed = Names::load(conn, pair.old)?;
        Ok(sides
            .new_symbols()
            .into_iter()
            .filter(|case| {
                case.is_kind(SymbolKind::EnumMember) && !existed.contains(&case.qualified_name)
            })
            .filter(|case| {
                case.parent
                    .as_deref()
                    .is_some_and(|parent| sides.is_kind_on_both(parent, SymbolKind::Enum))
            })
            .map(|case| {
                case.finding(
                    self,
                    &[("kind", &case.kind), ("symbol", &case.qualified_name)],
                )
            })
            .collect())
    }
}
