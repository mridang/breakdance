//! The enum case rule: a public enum gains a case that the old snapshot did not have.

use super::helpers::{all_names, finding, sides};
use super::public::Public;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeMap;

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
        crate::ir::category_table::category_of(self.id())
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
        let (old, new) = sides(conn, pair)?;
        let existed = all_names(conn, pair.old)?;
        let is_enum = |side: &BTreeMap<String, Public>, name: &str| {
            side.get(name)
                .is_some_and(|p| p.kind == SymbolKind::Enum.as_str())
        };
        let mut out = Vec::new();
        for case in new.values() {
            if case.kind != SymbolKind::EnumMember.as_str()
                || existed.contains(&case.qualified_name)
            {
                continue;
            }
            let Some(parent) = case.parent.as_deref() else {
                continue;
            };
            if is_enum(&old, parent) && is_enum(&new, parent) {
                out.push(finding(
                    self,
                    case,
                    &[("kind", &case.kind), ("symbol", &case.qualified_name)],
                ));
            }
        }
        Ok(out)
    }
}
