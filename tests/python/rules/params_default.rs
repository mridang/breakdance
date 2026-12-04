//! The PARAMETER_CHANGED_REQUIRED, PARAMETER_CHANGED_DEFAULT and PARAMETER_ADDED_REQUIRED rules.

use super::parameter_fixtures::{f, two_positional};
use super::testing::{package, param, run};
use super_ast::languages::python::rules::params::*;
use super_ast::model::ParamKind as Model;

#[test]
fn a_changed_default_is_one_finding_with_both_texts() {
    let old = package(vec![f(vec![param(
        "a",
        Model::Positional,
        true,
        Some("1"),
    )])]);
    let new = package(vec![f(vec![param(
        "a",
        Model::Positional,
        true,
        Some("2"),
    )])]);
    let findings = run(&ParameterChangedDefault, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "default of parameter a: 1 -> 2 of pkg.f changed"
    );
}

#[test]
fn an_unchanged_default_gives_no_finding() {
    let old = package(vec![f(vec![param(
        "a",
        Model::Positional,
        true,
        Some("1"),
    )])]);
    assert!(run(&ParameterChangedDefault, &old, &old).is_empty());
}

#[test]
fn a_new_required_parameter_is_one_finding() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![
        param("a", Model::Positional, false, None),
        param("b", Model::Positional, false, None),
        param("c", Model::Positional, false, None),
    ])]);
    let findings = run(&ParameterAddedRequired, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "required parameter c was added to pkg.f"
    );
}

#[test]
fn a_new_optional_parameter_gives_no_finding() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![
        param("a", Model::Positional, false, None),
        param("b", Model::Positional, false, None),
        param("c", Model::Positional, true, Some("0")),
    ])]);
    assert!(run(&ParameterAddedRequired, &old, &new).is_empty());
}
