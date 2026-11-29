//! The RETURN_TYPE_CHANGED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::{in_public_container, public_or_protected};
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A public or protected method of a public container has another result type. The parameter
/// types are part of the method's id, so a changed parameter list is a removed method instead.
fn return_type_changed(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| {
            o.kind == Some(SymbolKind::Method)
                && public_or_protected(o)
                && in_public_container(old, o)
        })
        .filter(|o| {
            new.get(&o.qualified).is_some_and(|n| {
                n.kind == Some(SymbolKind::Method)
                    && o.returns.is_some()
                    && n.returns.is_some()
                    && n.returns != o.returns
            })
        })
        .map(|o| o.qualified.clone())
        .collect()
}

/// Catches a public or protected method of a public class whose result type changes.
/// Example: `public int size()` becomes `public long size()`.
/// It breaks users because callers that use the old result type stop compiling.
/// Exceptions: methods where either side has no recorded result type, and methods of a non-public
/// container.
pub struct ReturnTypeChanged;

impl Rule for ReturnTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "RETURN_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed return type"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, return_type_changed)
    }
}
