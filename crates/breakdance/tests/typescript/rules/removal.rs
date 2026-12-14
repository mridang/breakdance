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
