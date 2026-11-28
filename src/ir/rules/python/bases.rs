//! CLASS_REMOVED_BASE (Griffe's ClassRemovedBaseBreakage): a base class of the old class is not
//! among the bases of the new class at the same path. A base is compared by its canonical name
//! (see `Comparison::canonical_base`), so an import alias of the same target is the same base.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::{SymbolRow, relations_of, type_row};
use crate::ir::vocab::RelationKind;
use anyhow::Result;
use rusqlite::Connection;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::rules::python::testing::{alias, base, class, package, run};

    fn with_base(text: &str) -> crate::model::Symbol {
        let mut c = class("pkg.C", "pkg");
        c.supertypes.push(base(text));
        c
    }

    #[test]
    fn a_removed_base_is_one_finding_named_by_its_text() {
        let old = package(vec![with_base("ValueError")]);
        let new = package(vec![with_base("RuntimeError")]);
        let findings = run(&ClassRemovedBase, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "pkg.C");
        assert_eq!(
            findings[0].message,
            "pkg.C no longer inherits from ValueError"
        );
    }

    #[test]
    fn an_alias_to_a_different_target_is_a_removed_base() {
        let old = package(vec![
            alias("Error", "pkg", "builtins.ValueError"),
            with_base("Error"),
        ]);
        let new = package(vec![
            alias("Error", "pkg", "builtins.RuntimeError"),
            with_base("Error"),
        ]);
        let findings = run(&ClassRemovedBase, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "pkg.C no longer inherits from builtins.ValueError"
        );
    }

    #[test]
    fn two_aliases_of_one_target_are_the_same_base() {
        let old = package(vec![
            alias("Error", "pkg", "builtins.ValueError"),
            with_base("Error"),
        ]);
        let new = package(vec![
            alias("Other", "pkg", "builtins.ValueError"),
            with_base("Other"),
        ]);
        assert!(run(&ClassRemovedBase, &old, &new).is_empty());
    }

    #[test]
    fn an_added_base_gives_no_finding() {
        let old = package(vec![with_base("ValueError")]);
        let mut both = with_base("ValueError");
        both.supertypes.push(base("TypeError"));
        let new = package(vec![both]);
        assert!(run(&ClassRemovedBase, &old, &new).is_empty());
    }
}
