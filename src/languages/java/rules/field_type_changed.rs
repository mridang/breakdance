//! The FIELD_TYPE_CHANGED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::{in_public_container, public_or_protected};
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// A public or protected field or constant of a public container has another declared type.
fn field_type_changed(old: &Side, new: &Side) -> Vec<String> {
    old.symbols()
        .iter()
        .filter(|o| {
            matches!(o.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                && public_or_protected(o)
                && in_public_container(old, o)
        })
        .filter(|o| {
            new.get(&o.qualified)
                .is_some_and(|n| n.kind == o.kind && n.type_text != o.type_text)
        })
        .map(|o| o.qualified.clone())
        .collect()
}

/// Catches a public or protected field or constant of a public class whose declared type changes.
/// Example: `public int count;` becomes `public long count;`.
/// It breaks users because code that reads or assigns the field with the old type stops compiling.
/// Exceptions: fields with the same type text, and fields of a non-public container.
pub struct FieldTypeChanged;

impl Rule for FieldTypeChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "FIELD_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} changed type"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, field_type_changed)
    }
}
