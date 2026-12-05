//! RETURN_TYPE_CHANGED: a return annotation disappears.

use super::testing::{function, package, run};
use super_ast::languages::python::rules::return_type_changed::*;
use super_ast::model::Kind;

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
    let findings = run(&ReturnTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "return type of pkg.f changed: int -> (none)"
    );
}

#[test]
fn a_changed_return_annotation_is_one_finding() {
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
    let findings = run(&ReturnTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "return type of pkg.f changed: int -> str"
    );
}

#[test]
fn a_return_annotation_widened_to_none_is_one_finding() {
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
        Some("int | None"),
    )]);
    let findings = run(&ReturnTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "return type of pkg.f changed: int -> int | None"
    );
}

#[test]
fn a_return_annotation_narrowed_from_none_gives_no_finding() {
    let old = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int | None"),
    )]);
    let new = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int"),
    )]);
    assert!(run(&ReturnTypeChanged, &old, &new).is_empty());
}
