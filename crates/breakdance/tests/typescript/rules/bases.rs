//! TypeScript rule tests: bases.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::*;

#[test]
fn class_removed_base_reports_a_dropped_extends() {
    let mut child = class("Child");
    child.supertypes = vec![Supertype {
        relation: "extends".into(),
        ty: TypeRef::text("Base"),
    }];
    let old = snapshot(vec![class("Base"), child]);
    let new = snapshot(vec![class("Base"), class("Child")]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Child");
    assert_eq!(findings[0].facts.code, Code::ParentRemoved);
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "Child");
    assert_eq!(findings[0].facts.before.as_deref(), Some("Base"));
    assert_eq!(
        findings[0].message,
        "The class Child no longer extends or implements Base. Code that uses it that way fails."
    );
}

fn store(relation: Option<&str>) -> breakdance::model::Symbol {
    let mut s = class("Store");
    s.supertypes = relation
        .map(|relation| Supertype {
            relation: relation.into(),
            ty: TypeRef::text("Labelled"),
        })
        .into_iter()
        .collect();
    s
}

#[test]
fn a_class_that_stops_implementing_an_interface_is_for_review() {
    let old = snapshot(vec![store(Some("implements"))]);
    let new = snapshot(vec![store(None)]);
    let findings = run(&ClassImplementsRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "TYPE_IMPLEMENTS_REMOVED");
    assert_eq!(findings[0].severity, breakdance::ir::rule::Severity::Review);
    assert_eq!(findings[0].facts.before.as_deref(), Some("Labelled"));
    assert_eq!(
        findings[0].message,
        "The class Store no longer extends or implements Labelled. Review code that uses it that way, since it may no longer compile."
    );
}

#[test]
fn a_class_that_keeps_its_interface_or_drops_a_base_is_not_an_implements_change() {
    let kept = snapshot(vec![store(Some("implements"))]);
    assert!(run(&ClassImplementsRemoved, &kept, &kept).is_empty());
    let old = snapshot(vec![store(Some("extends"))]);
    let new = snapshot(vec![store(None)]);
    assert!(run(&ClassImplementsRemoved, &old, &new).is_empty());
    assert_eq!(run(&TypeSupertypeRemoved, &old, &new).len(), 1);
}

fn interface(name: &str, base: Option<&str>) -> Symbol {
    let mut s = member(None, name, Kind::Interface);
    s.supertypes = base
        .map(|base| Supertype {
            relation: "extends".into(),
            ty: TypeRef::text(base),
        })
        .into_iter()
        .collect();
    s
}

fn inherited(mut s: Symbol, origin: &str) -> Symbol {
    s.ext.insert("inherited_from".into(), origin.into());
    s
}

fn found(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(rule, symbol)| (rule.to_string(), symbol.to_string()))
        .collect()
}

#[test]
fn a_property_that_goes_with_a_dropped_parent_is_only_the_parent_row() {
    let base = [interface("Base", None), property("Base", "a", false, false)];
    let old = snapshot(
        [
            base.to_vec(),
            vec![
                interface("X", Some("Base")),
                inherited(property("X", "a", false, false), "Base#a"),
                property("X", "b", false, false),
            ],
        ]
        .concat(),
    );
    let new = snapshot(
        [
            base.to_vec(),
            vec![interface("X", None), property("X", "b", false, false)],
        ]
        .concat(),
    );
    assert_eq!(
        run_all(&old, &new),
        found(&[("TYPE_SUPERTYPE_REMOVED", "X")])
    );
}

#[test]
fn a_property_of_the_interface_itself_is_still_removed_when_its_parent_goes() {
    let old = snapshot(vec![
        interface("Base", None),
        interface("X", Some("Base")),
        property("X", "b", false, false),
    ]);
    let new = snapshot(vec![interface("Base", None), interface("X", None)]);
    assert_eq!(
        run_all(&old, &new),
        found(&[
            ("OBJECT_DECLARATION_REMOVED", "X.b"),
            ("TYPE_SUPERTYPE_REMOVED", "X"),
        ])
    );
}
