//! RETURN_CHANGED_TYPE: a return annotation disappears.

use super::testing::{function, package, run};
use super_ast::languages::python::rules::returns::*;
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
