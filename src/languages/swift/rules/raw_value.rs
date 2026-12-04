//! The raw value rule: an enum case keeps its name but its raw value changes.

use super::facts::kind_is;
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// CONSTANT_VALUE_CHANGED catches an enum case whose raw value changes while its name stays.
///
/// Old: `public enum Code: Int { case ok = 200 }`. New: `public enum Code: Int { case ok = 201 }`.
/// Code that
/// stores or sends the raw value gets a different number for the same case.
///
/// It breaks users because the raw value is the persisted or wire representation of the case.
/// Exceptions:
/// only a case with a raw value on both sides is compared, so a case that gains or loses its value
/// is not
/// reported.
pub struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed its raw value from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(_, after)| kind_is(after, SymbolKind::EnumMember))
            .filter_map(|(before, after)| match (&before.value, &after.value) {
                (Some(from), Some(to)) if from != to => Some(finding(
                    self,
                    after,
                    &[
                        ("symbol", &after.qualified_name),
                        ("from", from),
                        ("to", to),
                    ],
                )),
                _ => None,
            })
            .collect())
    }
}
