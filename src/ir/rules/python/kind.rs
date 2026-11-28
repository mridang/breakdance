//! OBJECT_CHANGED_KIND (Griffe's ObjectChangedKindBreakage): a member at the same path has a
//! different Griffe kind on the two sides. Unresolved kinds are never paired, so they never match.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

pub struct ObjectChangedKind;

const MESSAGE: &str = "{symbol} changed kind ({detail})";

impl Rule for ObjectChangedKind {
    fn id(&self) -> &'static str {
        "OBJECT_CHANGED_KIND"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        Ok(cmp
            .pairs()
            .into_iter()
            .filter(|p| p.go != p.gn)
            .map(|p| finding(self, p.new, &format!("{} -> {}", p.go, p.gn)))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::rules::python::testing::{class, function, member, package, param, run};
    use crate::model::{Kind, ParamKind};

    #[test]
    fn a_function_that_becomes_an_attribute_is_one_finding() {
        let old = package(vec![function("pkg.f", Kind::Function, "pkg", vec![], None)]);
        let new = package(vec![member("pkg.f", Kind::Variable, "pkg")]);
        let findings = run(&ObjectChangedKind, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "pkg.f");
        assert_eq!(
            findings[0].message,
            "pkg.f changed kind (function -> attribute)"
        );
    }

    #[test]
    fn a_class_that_becomes_a_protocol_keeps_the_class_kind() {
        let old = package(vec![class("pkg.C", "pkg")]);
        let new = package(vec![member("pkg.C", Kind::Protocol, "pkg")]);
        assert!(run(&ObjectChangedKind, &old, &new).is_empty());
    }

    #[test]
    fn an_unchanged_parameter_list_gives_no_finding() {
        let params = || vec![param("a", ParamKind::Positional, false, None)];
        let old = package(vec![function(
            "pkg.f",
            Kind::Function,
            "pkg",
            params(),
            None,
        )]);
        assert!(run(&ObjectChangedKind, &old, &old).is_empty());
    }
}
