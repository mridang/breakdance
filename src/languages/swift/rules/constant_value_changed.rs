//! The raw value rule: an enum case keeps its name but its raw value changes.

use super::facts::Sides;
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
        crate::ir::rule::Category::Value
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
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter(|c| c.new().is_kind(SymbolKind::EnumMember))
            .filter_map(|c| {
                let (from, to) = (c.old().value.as_ref()?, c.new().value.as_ref()?);
                (from != to).then(|| {
                    c.new().finding(
                        self,
                        &[
                            ("symbol", &c.new().qualified_name),
                            ("from", from),
                            ("to", to),
                        ],
                    )
                })
            })
            .collect())
    }
}
