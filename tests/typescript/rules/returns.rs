//! TypeScript rule tests: returns.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::returns::*;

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
    let findings = run(&ReturnChangedType, &old, &new);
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
    assert!(run(&ReturnChangedType, &old, &new).is_empty());
}
