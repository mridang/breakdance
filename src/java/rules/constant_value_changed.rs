//! The CONSTANT_VALUE_CHANGED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::{in_public_container, public_or_protected};
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A public or protected constant of a public container has another value on the new side.
fn constant_value_changed(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| {
            o.kind == Some(SymbolKind::Constant)
                && public_or_protected(o)
                && in_public_container(old, o)
        })
        .filter(|o| {
            new.get(&o.qualified).is_some_and(|n| {
                n.kind == Some(SymbolKind::Constant)
                    && matches!((&o.value, &n.value), (Some(a), Some(b)) if a != b)
            })
        })
        .map(|o| o.qualified.clone())
        .collect()
}

/// Catches a public or protected constant of a public class whose value differs on the new side.
/// Example: `public static final int MAX = 3;` becomes `... = 4;`.
/// It breaks users because compiled callers inline the old value and keep it until they are
/// rebuilt.
/// Exceptions: constants with the same value, and constants of a non-public container.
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
        "{kind} {symbol} changed constant value"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, constant_value_changed)
    }
}
