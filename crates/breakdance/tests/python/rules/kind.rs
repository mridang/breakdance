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
        "pkg.f changed kind (function -> attribute)"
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
