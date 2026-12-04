//! The PARAMETER_DECLARATION_REMOVED, PARAMETER_ORDER_CHANGED and PARAMETER_KIND_CHANGED rules over function pairs.

use super::parameter_fixtures::{f, two_positional};
use super::testing::{package, param, run};
use super_ast::languages::python::rules::{
    parameter_declaration_removed::*, parameter_kind_changed::*, parameter_order_changed::*,
    parameter_required_changed::*,
};
use super_ast::model::ParamKind as Model;

#[test]
fn removing_a_parameter_is_one_finding_named_by_it() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    let findings = run(&ParameterDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "parameter b was removed from pkg.f");
}

#[test]
fn a_removed_keyword_only_parameter_swallowed_by_kwargs_gives_no_finding() {
    let old = package(vec![f(vec![param("k", Model::KeywordOnly, false, None)])]);
    let new = package(vec![f(vec![param(
        "kw",
        Model::KeywordVariadic,
        false,
        None,
    )])]);
    assert!(run(&ParameterDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn swapping_positional_parameters_moves_both() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![
        param("b", Model::Positional, false, None),
        param("a", Model::Positional, false, None),
    ])]);
    let findings = run(&ParameterOrderChanged, &old, &new);
    assert_eq!(findings.len(), 2);
    assert_eq!(
        findings[0].message,
        "parameter a: position 0 -> 1 of pkg.f moved"
    );
}

#[test]
fn a_positional_parameter_that_keeps_its_index_is_not_moved() {
    let old = package(vec![two_positional()]);
    assert!(run(&ParameterOrderChanged, &old, &old).is_empty());
}

#[test]
fn a_positional_only_parameter_made_keyword_only_changes_kind() {
    let old = package(vec![f(vec![param(
        "a",
        Model::PositionalOnly,
        false,
        None,
    )])]);
    let new = package(vec![f(vec![param("a", Model::KeywordOnly, false, None)])]);
    let findings = run(&ParameterKindChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "parameter a: positional_only -> keyword_only of pkg.f changed kind"
    );
}

#[test]
fn unchanged_variadic_parameters_do_not_change_kind() {
    let params = || {
        vec![
            param("args", Model::Variadic, false, None),
            param("kwargs", Model::KeywordVariadic, false, None),
        ]
    };
    let old = package(vec![f(params())]);
    assert!(run(&ParameterKindChanged, &old, &old).is_empty());
}

#[test]
fn an_optional_parameter_that_becomes_required_is_one_finding() {
    let old = package(vec![f(vec![param(
        "a",
        Model::Positional,
        true,
        Some("1"),
    )])]);
    let new = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    let findings = run(&ParameterRequiredChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "parameter a of pkg.f became required");
}

#[test]
fn a_required_parameter_that_stays_required_gives_no_finding() {
    let old = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    assert!(run(&ParameterRequiredChanged, &old, &old).is_empty());
}
