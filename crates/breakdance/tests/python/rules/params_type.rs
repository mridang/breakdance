//! The PARAMETER_TYPE_CHANGED rule: annotations that change, and annotations that only widen.

use super::parameter_fixtures::{f, two_positional};
use super::testing::{package, param, run, without};
use breakdance::languages::python::rules::{
    parameter_declaration_removed::*, parameter_type_changed::*,
};
use breakdance::model::ParamKind as Model;

fn annotated(name: &str, ty: &str) -> breakdance::model::Param {
    let mut p = param(name, Model::Positional, false, None);
    p.ty = Some(breakdance::model::TypeRef::text(ty));
    p
}

#[test]
fn a_changed_annotation_is_one_finding_with_both_texts() {
    let old = package(vec![f(vec![annotated("a", "int")])]);
    let new = package(vec![f(vec![annotated("a", "str")])]);
    let findings = run(&ParameterTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The parameter a of the function f changed from int to str. Code written for the old type can fail."
    );
}

#[test]
fn widening_an_annotation_to_optional_gives_no_finding() {
    let old = package(vec![f(vec![annotated("a", "int")])]);
    let new = package(vec![f(vec![annotated("a", "int | None")])]);
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_parameter_without_an_annotation_on_one_side_gives_no_finding() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![
        annotated("a", "int"),
        param("b", Model::Positional, false, None),
    ])]);
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_function_missing_from_the_new_snapshot_is_not_a_pair() {
    let old = package(vec![two_positional()]);
    let new = without(&old, "pkg.f");
    assert!(run(&ParameterDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn a_changed_parameter_type_names_the_parameter_and_both_types() {
    use breakdance::ir::taxonomy::Code;
    let old = package(vec![f(vec![annotated("a", "int")])]);
    let new = package(vec![f(vec![annotated("a", "str")])]);
    let findings = run(&ParameterTypeChanged, &old, &new);
    assert_eq!(findings[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("int"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("str"));
}
