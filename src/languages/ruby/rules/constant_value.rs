//! The Ruby constant rule: a public constant whose assigned value changes.

use super::finding::finding;
use super::symbols::{matched, symbols};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::{SymbolKind, Visibility};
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
        "public {kind} {symbol} changed value from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = (symbols(conn, pair.old)?, symbols(conn, pair.new)?);
        let mut out = Vec::new();
        for (o, n) in matched(&old, &new) {
            if o.kind != Some(SymbolKind::Constant) || o.visibility != Some(Visibility::Public) {
                continue;
            }
            if let (Some(from), Some(to)) = (&o.value, &n.value) {
                if from != to {
                    out.push(finding(
                        self,
                        o,
                        n,
                        &[("from", from.as_str()), ("to", to.as_str())],
                    ));
                }
            }
        }
        Ok(out)
    }
}
