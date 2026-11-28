//! RETURN_CHANGED_TYPE (Griffe's ReturnChangedTypeBreakage): Griffe only reports a return
//! annotation that disappeared. Any other change of the return type counts as compatible.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::{signature_of, type_row};
use anyhow::Result;
use rusqlite::Connection;

pub struct ReturnChangedType;

const MESSAGE: &str = "return type of {symbol} changed: {detail}";

/// The return annotation text of a callable, if it has one.
fn return_text(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    let Some(id) = signature_of(conn, symbol_id)?.and_then(|s| s.returns_type_id) else {
        return Ok(None);
    };
    Ok(Some(type_row(conn, id)?.text))
}

impl Rule for ReturnChangedType {
    fn id(&self) -> &'static str {
        "RETURN_CHANGED_TYPE"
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
            .filter(|p| p.go == "function" && p.gn == "function")
        {
            let Some(old) = return_text(conn, p.old.id)? else {
                continue;
            };
            if return_text(conn, p.new.id)?.is_none() {
                out.push(finding(self, p.new, &format!("{old} -> (none)")));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::rules::python::testing::{function, package, run};
    use crate::model::Kind;

    #[test]
    fn a_removed_return_annotation_is_one_finding() {
        let old = package(vec![function(
            "pkg.f",
            Kind::Function,
            "pkg",
            vec![],
            Some("int"),
        )]);
        let new = package(vec![function("pkg.f", Kind::Function, "pkg", vec![], None)]);
        let findings = run(&ReturnChangedType, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "return type of pkg.f changed: int -> (none)"
        );
    }

    #[test]
    fn a_different_return_annotation_gives_no_finding() {
        let old = package(vec![function(
            "pkg.f",
            Kind::Function,
            "pkg",
            vec![],
            Some("int"),
        )]);
        let new = package(vec![function(
            "pkg.f",
            Kind::Function,
            "pkg",
            vec![],
            Some("str"),
        )]);
        assert!(run(&ReturnChangedType, &old, &new).is_empty());
    }
}
