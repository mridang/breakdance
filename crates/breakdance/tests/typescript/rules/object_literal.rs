//! TypeScript rule tests: a variable typed by an object literal, whose members are compared one by
//! one.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use serde_json::json;

/// The exported variable `default` typed by an object literal, with the given members.
fn object(members: Vec<breakdance::model::Symbol>) -> breakdance::model::Snapshot {
    let mut owner = member(None, "default", breakdance::model::Kind::Variable);
    owner.ext.insert("object_literal".into(), json!(true));
    let mut symbols = vec![owner];
    symbols.extend(members);
    snapshot(symbols)
}

#[test]
fn a_member_that_gains_an_optional_parameter_is_not_reported() {
    let old = object(vec![callable(
        Some("default"),
        "publish",
        &[("config", "Config", false)],
        None,
    )]);
    let new = object(vec![callable(
        Some("default"),
        "publish",
        &[("config", "Config", false), ("dryRun", "boolean", true)],
        None,
    )]);
    assert!(run(&ParameterRequiredAdded, &old, &new).is_empty());
}

#[test]
fn a_member_that_gains_a_required_parameter_is_reported() {
    let old = object(vec![callable(
        Some("default"),
        "publish",
        &[("config", "Config", false)],
        None,
    )]);
    let new = object(vec![callable(
        Some("default"),
        "publish",
        &[("config", "Config", false), ("dryRun", "boolean", false)],
        None,
    )]);
    assert_eq!(run(&ParameterRequiredAdded, &old, &new).len(), 1);
}

#[test]
fn a_member_whose_boolean_parameter_narrows_to_true_is_reported() {
    let old = object(vec![callable(
        Some("default"),
        "analyze",
        &[("dryRun", "boolean", true)],
        None,
    )]);
    let new = object(vec![callable(
        Some("default"),
        "analyze",
        &[("dryRun", "true", true)],
        None,
    )]);
    let findings = run(&ParameterTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "analyze");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("default"));
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("dryRun"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("boolean"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("true"));
    assert_eq!(
        findings[0].message,
        "The parameter dryRun of the method analyze changed from boolean to true. Code written for the old type can fail."
    );
}

#[test]
fn a_member_whose_return_type_changes_from_void_promise_to_boolean_promise_is_reported() {
    let old = object(vec![callable(
        Some("default"),
        "publish",
        &[],
        Some("Promise<void>"),
    )]);
    let new = object(vec![callable(
        Some("default"),
        "publish",
        &[],
        Some("Promise<boolean>"),
    )]);
    assert_eq!(run(&ReturnTypeChanged, &old, &new).len(), 1);
}

#[test]
fn a_member_dropped_from_the_object_is_reported_as_removed() {
    let old = object(vec![
        callable(Some("default"), "prepare", &[], None),
        callable(Some("default"), "publish", &[], None),
    ]);
    let new = object(vec![callable(Some("default"), "publish", &[], None)]);
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "default.prepare");
    assert_eq!(findings[0].facts.code, Code::DeclarationRemoved);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "prepare");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("default"));
}
