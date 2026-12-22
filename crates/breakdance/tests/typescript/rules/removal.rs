//! TypeScript rule tests: removal.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::ir::rule::Severity;
use breakdance::languages::typescript::rules::*;
use breakdance::model::Visibility as ModelVisibility;
use breakdance::model::*;

#[test]
fn object_declaration_removed_reports_a_removed_public_function() {
    let old = snapshot(vec![
        callable(None, "greet", &[("name", "string", false)], Some("string")),
        callable(None, "keep", &[], None),
    ]);
    let new = snapshot(vec![callable(None, "keep", &[], None)]);
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "OBJECT_DECLARATION_REMOVED");
    assert_eq!(findings[0].severity, Severity::Breaking);
    assert_eq!(findings[0].symbol, "greet");
    assert_eq!(findings[0].facts.code, Code::DeclarationRemoved);
    assert_eq!(findings[0].facts.kind, "function");
    assert_eq!(findings[0].facts.name, "greet");
    assert_eq!(
        findings[0].message,
        "The function greet was removed. Code that uses it fails."
    );
}

#[test]
fn object_declaration_removed_ignores_a_changed_signature_at_the_same_path() {
    let old = snapshot(vec![callable(
        None,
        "send",
        &[("payload", "string", false)],
        None,
    )]);
    let new = snapshot(vec![callable(
        None,
        "send",
        &[("payload", "number", false)],
        None,
    )]);
    assert!(run(&ObjectDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn object_declaration_removed_ignores_a_removed_private_member() {
    let mut private = member(Some("Store"), "get", Kind::Method);
    private.visibility = ModelVisibility::Private;
    let old = snapshot(vec![class("Store"), private]);
    let new = snapshot(vec![class("Store")]);
    assert!(run(&ObjectDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn a_removed_container_reports_only_itself() {
    let old = snapshot(vec![
        class("Store"),
        member(Some("Store"), "get", Kind::Method),
    ]);
    let new = snapshot(vec![]);
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Store");
}

#[test]
fn object_changed_kind_reports_a_class_that_became_an_interface() {
    let old = snapshot(vec![class("Service")]);
    let new = snapshot(vec![member(None, "Service", Kind::Interface)]);
    let findings = run(&ObjectKindChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Service");
    assert_eq!(findings[0].facts.code, Code::DeclarationKindChanged);
    assert_eq!(findings[0].facts.kind, "interface");
    assert_eq!(findings[0].facts.name, "Service");
    assert_eq!(findings[0].facts.before.as_deref(), Some("class"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("interface"));
    assert_eq!(
        findings[0].message,
        "Service changed kind from class to interface. Code that relies on the old kind fails."
    );
    assert!(run(&ObjectDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn a_removed_function_carries_the_snapshot_package_and_no_namespace() {
    let old = snapshot(vec![
        callable(None, "greet", &[("name", "string", false)], None),
        callable(None, "keep", &[], None),
    ]);
    let new = snapshot(vec![callable(None, "keep", &[], None)]);
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.package.as_deref(), Some("demo"));
    assert_eq!(findings[0].facts.namespace, None);
}

fn overloads(name: &str, params: &[&str]) -> Vec<Symbol> {
    params
        .iter()
        .map(|ty| callable(None, name, &[("a", ty, false)], Some("void")))
        .collect()
}

#[test]
fn a_removed_overload_of_a_function_is_reported_under_its_signature() {
    let old = snapshot(overloads("parse", &["string", "number"]));
    let new = snapshot(overloads("parse", &["string"]));
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "parse(number)");
    assert_eq!(findings[0].facts.name, "parse(number)");
    assert_eq!(
        findings[0].message,
        "The function parse(number) was removed. Code that uses it fails."
    );
}

#[test]
fn a_removed_overload_of_a_constructor_is_reported() {
    let ctor = |ty: &str| {
        let mut s = callable(Some("Box"), "constructor", &[("a", ty, false)], Some("Box"));
        s.kind = Kind::Constructor;
        s
    };
    let old = snapshot(vec![class("Box"), ctor("string"), ctor("number")]);
    let new = snapshot(vec![class("Box"), ctor("string")]);
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Box.constructor(number)");
    assert_eq!(findings[0].facts.kind, "constructor");
}

#[test]
fn overloads_merged_into_one_that_takes_both_are_not_removed() {
    let old = snapshot(overloads("parse", &["string", "number"]));
    let new = snapshot(overloads("parse", &["string | number"]));
    assert!(run(&ObjectDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn overloads_that_all_remain_are_not_removed() {
    let old = snapshot(overloads("parse", &["string", "number"]));
    let new = snapshot(overloads("parse", &["number", "string", "boolean"]));
    assert!(run(&ObjectDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn an_overload_replaced_by_one_that_does_not_take_its_calls_is_removed() {
    let old = snapshot(overloads("parse", &["string", "number"]));
    let new = snapshot(overloads("parse", &["string", "boolean"]));
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "parse(number)");
}

#[test]
fn a_removed_namespace_reads_as_a_namespace() {
    let mut ns = member(None, "Legacy", Kind::Other);
    ns.ext.insert("ts_kind".into(), "namespace".into());
    let old = snapshot(vec![ns]);
    let findings = run(&ObjectDeclarationRemoved, &old, &snapshot(vec![]));
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The namespace Legacy was removed. Code that uses it fails."
    );
}
