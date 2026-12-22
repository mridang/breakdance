//! OBJECT_KIND_CHANGED: a member at the same path changes its Griffe kind.

use super::testing::{class, function, member, package, param, run};
use breakdance::languages::python::rules::object_kind_changed::*;
use breakdance::model::{Kind, ParamKind};

#[test]
fn a_function_that_becomes_an_attribute_is_one_finding() {
    let old = package(vec![function("pkg.f", Kind::Function, "pkg", vec![], None)]);
    let new = package(vec![member("pkg.f", Kind::Variable, "pkg")]);
    let findings = run(&ObjectKindChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.f");
    assert_eq!(
        findings[0].message,
        "f changed kind from function to attribute. Code that relies on the old kind fails."
    );
}

#[test]
fn a_class_that_becomes_a_protocol_keeps_the_class_kind() {
    let old = package(vec![class("pkg.C", "pkg")]);
    let new = package(vec![member("pkg.C", Kind::Protocol, "pkg")]);
    assert!(run(&ObjectKindChanged, &old, &new).is_empty());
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
    assert!(run(&ObjectKindChanged, &old, &old).is_empty());
}

#[test]
fn a_kind_change_carries_the_griffe_kinds_before_and_after() {
    use breakdance::ir::taxonomy::Code;
    let old = package(vec![function("pkg.f", Kind::Function, "pkg", vec![], None)]);
    let new = package(vec![member("pkg.f", Kind::Field, "pkg")]);
    let findings = run(&ObjectKindChanged, &old, &new);
    assert_eq!(findings[0].facts.code, Code::DeclarationKindChanged);
    assert_eq!(findings[0].facts.before.as_deref(), Some("function"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("attribute"));
}

fn callable(name: &str, parameter: &str) -> breakdance::model::Symbol {
    function(
        &format!("pkg.{name}"),
        Kind::Function,
        "pkg",
        vec![param(parameter, ParamKind::Positional, false, None)],
        None,
    )
}

fn alias_of(name: &str, target: &str) -> breakdance::model::Symbol {
    let mut s = member(&format!("pkg.{name}"), Kind::Variable, "pkg");
    s.value = Some(target.into());
    s
}

#[test]
fn a_function_kept_as_an_alias_of_its_replacement_is_not_a_finding() {
    let old = package(vec![callable("old_name", "x")]);
    let new = package(vec![
        callable("new_name", "x"),
        alias_of("old_name", "new_name"),
    ]);
    assert!(run(&ObjectKindChanged, &old, &new).is_empty());
}

#[test]
fn a_function_kept_as_an_alias_of_a_function_that_takes_other_calls_is_a_finding() {
    let old = package(vec![callable("old_name", "x")]);
    let new = package(vec![
        callable("new_name", "y"),
        alias_of("old_name", "new_name"),
    ]);
    assert_eq!(run(&ObjectKindChanged, &old, &new).len(), 1);
}

#[test]
fn a_function_that_becomes_a_plain_value_is_a_finding() {
    let old = package(vec![callable("old_name", "x")]);
    let new = package(vec![callable("new_name", "x"), alias_of("old_name", "5")]);
    assert_eq!(run(&ObjectKindChanged, &old, &new).len(), 1);
}
