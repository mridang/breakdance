//! OBJECT_REMOVED (Griffe's ObjectRemovedBreakage): a public member of a shared container in the
//! old snapshot has no member with the same qualified name in the new one.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

pub struct ObjectRemoved;

const MESSAGE: &str = "public {kind} {symbol} was removed";

impl Rule for ObjectRemoved {
    fn id(&self) -> &'static str {
        "OBJECT_REMOVED"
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
            .old_members()
            .into_iter()
            .filter(|m| m.new.is_none())
            .map(|m| finding(self, m.old, ""))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::rules::python::testing::{class, member, package, run, without};
    use crate::model::Kind;

    fn method(parent: &str, name: &str) -> crate::model::Symbol {
        member(&format!("{parent}.{name}"), Kind::Method, parent)
    }

    #[test]
    fn identical_snapshots_give_no_findings() {
        let snap = package(vec![class("pkg.C", "pkg"), method("pkg.C", "m")]);
        assert!(run(&ObjectRemoved, &snap, &snap).is_empty());
    }

    #[test]
    fn removing_a_public_method_is_one_finding_with_the_kind_and_path() {
        let old = package(vec![class("pkg.C", "pkg"), method("pkg.C", "m")]);
        let new = without(&old, "pkg.C.m");
        let findings = run(&ObjectRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "OBJECT_REMOVED");
        assert_eq!(findings[0].symbol, "pkg.C.m");
        assert_eq!(findings[0].message, "public Method pkg.C.m was removed");
    }

    #[test]
    fn removing_a_private_method_gives_no_finding() {
        let mut private = method("pkg.C", "_m");
        private.visibility = crate::model::Visibility::Private;
        let old = package(vec![class("pkg.C", "pkg"), private]);
        let new = without(&old, "pkg.C._m");
        assert!(run(&ObjectRemoved, &old, &new).is_empty());
    }

    #[test]
    fn removing_a_class_reports_the_class_and_not_its_members() {
        let old = package(vec![class("pkg.C", "pkg"), method("pkg.C", "m")]);
        let new = without(&without(&old, "pkg.C"), "pkg.C.m");
        let findings = run(&ObjectRemoved, &old, &new);
        let symbols: Vec<&str> = findings.iter().map(|f| f.symbol.as_str()).collect();
        assert_eq!(symbols, ["pkg.C"]);
    }
}
