//! TypeScript rule tests: returns.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::{Kind, TypeRef};

#[test]
fn return_changed_type_reports_the_old_and_new_text() {
    let old = snapshot(vec![
        class("Box"),
        callable(Some("Box"), "size", &[], Some("string")),
    ]);
    let new = snapshot(vec![
        class("Box"),
        callable(Some("Box"), "size", &[], Some("number")),
    ]);
    let findings = run(&ReturnTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The method size now returns number, not string. Code that expects string fails."
    );
    assert_eq!(findings[0].facts.code, Code::ReturnTypeChanged);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "size");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Box"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("string"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("number"));
}

#[test]
fn return_changed_type_ignores_a_narrowing_to_literals() {
    let old = snapshot(vec![
        class("Box"),
        callable(Some("Box"), "kind", &[], Some("string")),
    ]);
    let new = snapshot(vec![
        class("Box"),
        callable(Some("Box"), "kind", &[], Some("\"a\" | \"b\"")),
    ]);
    assert!(run(&ReturnTypeChanged, &old, &new).is_empty());
}

#[test]
fn return_changed_type_ignores_a_narrowing_through_a_named_alias() {
    let mut alias = member(None, "ReleaseType", Kind::TypeAlias);
    alias.ty = Some(TypeRef::text("\"major\" | \"minor\""));
    let mut new = callable(
        Some("Box"),
        "analyze",
        &[],
        Some("Promise<ReleaseType | null>"),
    );
    new.ext.insert(
        "type_alias.ReleaseType".into(),
        serde_json::json!("\"major\" | \"minor\""),
    );
    let old = snapshot(vec![
        class("Box"),
        callable(Some("Box"), "analyze", &[], Some("Promise<string | null>")),
    ]);
    let new = snapshot(vec![class("Box"), new, alias]);
    assert!(run(&ReturnTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_return_made_readonly_is_reported_and_one_made_mutable_is_not() {
    let returning = |ty: &str| {
        snapshot(vec![
            class("Box"),
            callable(Some("Box"), "items", &[], Some(ty)),
        ])
    };
    let made_readonly = run(
        &ReturnTypeChanged,
        &returning("string[]"),
        &returning("readonly string[]"),
    );
    assert_eq!(made_readonly.len(), 1);
    let made_mutable = run(
        &ReturnTypeChanged,
        &returning("readonly string[]"),
        &returning("string[]"),
    );
    assert!(made_mutable.is_empty());
}

fn guard(returns: &str) -> breakdance::model::Snapshot {
    snapshot(vec![callable(
        None,
        "isText",
        &[("x", "unknown", false)],
        Some(returns),
    )])
}

#[test]
fn a_boolean_that_becomes_a_type_predicate_is_not_reported() {
    assert!(run(&ReturnTypeChanged, &guard("boolean"), &guard("x is string")).is_empty());
}

#[test]
fn a_type_predicate_that_becomes_boolean_is_reported() {
    assert_eq!(
        run(&ReturnTypeChanged, &guard("x is string"), &guard("boolean")).len(),
        1
    );
}

#[test]
fn a_type_predicate_that_changes_its_type_is_reported() {
    assert_eq!(
        run(
            &ReturnTypeChanged,
            &guard("x is string"),
            &guard("x is number")
        )
        .len(),
        1
    );
}
