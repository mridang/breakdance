//! CLASS_REMOVED_BASE (Griffe's ClassRemovedBaseBreakage): a base class of the old class is not
//! among the bases of the new class at the same path. A base is compared by its canonical name
//! (see `Comparison::canonical_base`), so an import alias of the same target is the same base.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::{SymbolRow, relations_of, type_row};
use crate::ir::vocab::RelationKind;
use anyhow::Result;
use rusqlite::Connection;

/// Catches a base class the old class inherited from that the new class no longer lists.
/// Old: `class C(Base)`; new: `class C:`.
/// Code that relies on `isinstance(c, Base)` or on the methods `Base` provides breaks at run time.
/// Exceptions: a base written under an import alias of the same target counts as the same base.
pub struct ClassRemovedBase;

const MESSAGE: &str = "{symbol} no longer inherits from {detail}";

/// The canonical names of the bases of one class, in declaration order.
fn bases(conn: &Connection, cmp: &Comparison, old: bool, class: &SymbolRow) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for relation in relations_of(conn, class.id)? {
        if relation.kind != Some(RelationKind::Extends) {
            continue;
        }
        let ty = type_row(conn, relation.type_id)?;
        out.push(cmp.canonical_base(conn, old, class, &ty.text)?);
    }
    Ok(out)
}

impl Rule for ClassRemovedBase {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "CLASS_REMOVED_BASE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        let mut out = Vec::new();
        for p in cmp
            .pairs()
            .into_iter()
            .filter(|p| p.go == "class" && p.gn == "class")
        {
            let old = bases(conn, &cmp, true, p.old)?;
            let new = bases(conn, &cmp, false, p.new)?;
            for base in old.iter().filter(|b| !new.contains(b)) {
                out.push(finding(self, p.new, base));
            }
        }
        Ok(out)
    }
}
