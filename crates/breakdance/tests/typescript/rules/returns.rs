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
        "Box.size return type changed: string -> number"
    );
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
