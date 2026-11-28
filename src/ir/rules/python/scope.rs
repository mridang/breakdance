//! MEMBER_BECAME_STATIC and MEMBER_BECAME_INSTANCE: a method stops or starts taking its receiver.
//! A method is instance-bound unless it is a `staticmethod` (modifier `static`) or a `classmethod`
//! (the adapter keeps that word as a raw modifier). A change of scope is reported once, under the
//! id of the scope the member moved to: a move to `static` or `classmethod` is MEMBER_BECAME_STATIC.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::modifiers_of;
use crate::ir::vocab::Modifier;
use anyhow::Result;
use rusqlite::Connection;

const MESSAGE: &str = "member {symbol} changed scope: {detail}";

/// What a method binds its first argument to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    Instance,
    Class,
    Static,
}

impl Scope {
    fn word(self) -> &'static str {
        match self {
            Scope::Instance => "instance",
            Scope::Class => "classmethod",
            Scope::Static => "static",
        }
    }
}

fn scope_of(conn: &Connection, symbol_id: i64) -> Result<Scope> {
    for m in modifiers_of(conn, symbol_id)? {
        if m.modifier == Some(Modifier::Static) {
            return Ok(Scope::Static);
        }
        if m.source_keyword == "classmethod" {
            return Ok(Scope::Class);
        }
    }
    Ok(Scope::Instance)
}

/// Every method pair whose scope changed and whose new scope `wanted` accepts.
fn check_scope(
    rule: &impl Rule,
    conn: &Connection,
    pair: SnapshotPair,
    wanted: fn(Scope) -> bool,
) -> Result<Vec<Finding>> {
    let cmp = Comparison::load(conn, pair)?;
    let mut out = Vec::new();
    for p in cmp
        .pairs()
        .into_iter()
        .filter(|p| p.go == "function" && p.gn == "function")
    {
        let old = scope_of(conn, p.old.id)?;
        let new = scope_of(conn, p.new.id)?;
        if old != new && wanted(new) {
            out.push(finding(
                rule,
                p.new,
                &format!("{} -> {}", old.word(), new.word()),
            ));
        }
    }
    Ok(out)
}

pub struct MemberBecameStatic;

impl Rule for MemberBecameStatic {
    fn id(&self) -> &'static str {
        "MEMBER_BECAME_STATIC"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        check_scope(self, conn, pair, |s| s != Scope::Instance)
    }
}

pub struct MemberBecameInstance;

impl Rule for MemberBecameInstance {
    fn id(&self) -> &'static str {
        "MEMBER_BECAME_INSTANCE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        check_scope(self, conn, pair, |s| s == Scope::Instance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::rules::python::testing::{class, member, package, run};
    use crate::model::Kind;

    /// A method `pkg.C.m` with the given modifier words, inside the class `pkg.C`.
    fn method(modifiers: &[&str]) -> crate::model::Symbol {
        let mut s = member("pkg.C.m", Kind::Method, "pkg.C");
        s.modifiers = modifiers.iter().map(|m| m.to_string()).collect();
        s
    }

    fn with(m: crate::model::Symbol) -> crate::model::Snapshot {
        package(vec![class("pkg.C", "pkg"), m])
    }

    #[test]
    fn an_instance_method_that_becomes_static_is_one_finding() {
        let old = with(method(&[]));
        let new = with(method(&["static"]));
        let findings = run(&MemberBecameStatic, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "member pkg.C.m changed scope: instance -> static"
        );
    }

    #[test]
    fn an_instance_method_that_becomes_a_classmethod_is_one_finding() {
        let old = with(method(&[]));
        let new = with(method(&["classmethod"]));
        let findings = run(&MemberBecameStatic, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "member pkg.C.m changed scope: instance -> classmethod"
        );
    }

    #[test]
    fn a_static_method_that_becomes_an_instance_method_is_one_finding() {
        let old = with(method(&["static"]));
        let new = with(method(&[]));
        assert_eq!(run(&MemberBecameInstance, &old, &new).len(), 1);
        assert!(run(&MemberBecameStatic, &old, &new).is_empty());
    }

    #[test]
    fn an_unchanged_scope_gives_no_finding() {
        let old = with(method(&["classmethod"]));
        assert!(run(&MemberBecameStatic, &old, &old).is_empty());
        assert!(run(&MemberBecameInstance, &old, &old).is_empty());
    }
}
