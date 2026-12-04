//! Parameter rules: removed, added, optional-to-required, positional-to-named and reordered
//! parameters.

use super::*;
use super_ast::model::ParamKind;

#[test]
fn removing_a_parameter_is_parameter_removed() {
    let old = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false), ("b", "int", false)], None),
    ]);
    let new = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false)], None),
    ]);
    let findings = run("PARAMETER_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.m");
}

#[test]
fn adding_a_required_parameter_is_added_required_and_an_optional_one_is_not() {
    let old = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false)], None),
    ]);
    let required = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false), ("b", "int", false)], None),
    ]);
    let optional = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false), ("b", "int", true)], None),
    ]);
    assert_eq!(run("PARAMETER_REQUIRED_ADDED", &old, &required).len(), 1);
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &optional).is_empty());
}

#[test]
fn an_optional_parameter_that_becomes_required_is_changed_required() {
    let old = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", true)], None),
    ]);
    let new = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false)], None),
    ]);
    let findings = run("PARAMETER_REQUIRED_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public pkg.C.m made the parameter a required"
    );
}

#[test]
fn a_positional_parameter_that_becomes_named_is_changed_kind() {
    let old = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false)], None),
    ]);
    let mut named = method("C", "m", &[], None);
    named.signature.as_mut().unwrap().params =
        vec![param("a", "int", false, ParamKind::KeywordOnly)];
    let new = snapshot(vec![class("C"), named]);
    let findings = run("PARAMETER_KIND_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public pkg.C.m changed the kind of parameter a: positional -> keyword_only"
    );
}

#[test]
fn swapping_positional_parameters_is_reordered() {
    let old = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false), ("b", "int", false)], None),
    ]);
    let new = snapshot(vec![
        class("C"),
        method("C", "m", &[("b", "int", false), ("a", "int", false)], None),
    ]);
    let findings = run("PARAMETER_ORDER_CHANGED", &old, &new);
    assert_eq!(findings.len(), 2);
}
