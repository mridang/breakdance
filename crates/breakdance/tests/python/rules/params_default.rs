//! The PARAMETER_REQUIRED_CHANGED, PARAMETER_DEFAULT_CHANGED and PARAMETER_REQUIRED_ADDED rules.

use super::parameter_fixtures::{f, two_positional};
use super::testing::{package, param, run};
use breakdance::languages::python::rules::{
    parameter_default_changed::*, parameter_required_added::*,
};
use breakdance::model::ParamKind as Model;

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
    let findings = run(&ParameterDefaultChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The default of a in the function f changed from 1 to 2. Calls that omit it behave differently."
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
    assert!(run(&ParameterDefaultChanged, &old, &old).is_empty());
}

#[test]
fn a_new_required_parameter_is_one_finding() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![
        param("a", Model::Positional, false, None),
        param("b", Model::Positional, false, None),
        param("c", Model::Positional, false, None),
    ])]);
    let findings = run(&ParameterRequiredAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The function f has a new parameter c. Calls written for the old signature can fail."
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
    assert!(run(&ParameterRequiredAdded, &old, &new).is_empty());
}

#[test]
fn a_changed_default_names_the_parameter_and_both_defaults() {
    use breakdance::ir::taxonomy::Code;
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
    let findings = run(&ParameterDefaultChanged, &old, &new);
    assert_eq!(findings[0].facts.code, Code::DefaultChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("1"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("2"));
}
