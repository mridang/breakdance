//! The Ruby constant rule: a public constant whose assigned value changes.

use super::facts::symbols::Symbols;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public constant whose assigned value changes.
///
/// Example: old `MAX = 10`, new `MAX = 20` reports `public Constant Client::MAX changed value from
/// 10 to 20`.
///
/// It breaks users because code that depends on the old value (limits, defaults, flags) now behaves
/// differently.
/// Exceptions: a constant without a value on either side is not compared, and a private constant is
/// not considered.
pub(crate) struct ConstantValueChanged;

impl Rule for ConstantValueChanged {
    fn category(&self) -> Category {
        Category::Value
    }

    fn id(&self) -> &'static str {
        "CONSTANT_VALUE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} changed value from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Symbols::load(conn, pair.old)?;
        let new = Symbols::load(conn, pair.new)?;
        old.each_pair(&new, |c| {
            if c.old.kind() != Some(SymbolKind::Constant) || !c.old.is_public() {
                return Ok(Vec::new());
            }
            Ok(match (c.old.value(), c.new.value()) {
                (Some(from), Some(to)) if from != to => {
                    vec![c.finding(self, &[("from", from), ("to", to)])]
                }
                _ => Vec::new(),
            })
        })
    }
}
