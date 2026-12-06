//! Parameter rules: removed, added, optional-to-required, positional-to-named and reordered
//! parameters.

use super::*;
use breakdance::model::ParamKind;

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

/// A method `C.m` whose only parameter is named `name` and passed by name.
fn named_method(name: &str) -> breakdance::model::Symbol {
    let mut m = method("C", "m", &[], None);
    m.signature.as_mut().unwrap().params = vec![param(name, "int", true, ParamKind::KeywordOnly)];
    m
}

#[test]
fn a_named_parameter_renamed_in_place_is_named_parameter_renamed() {
    let old = snapshot(vec![class("C"), named_method("a")]);
    let new = snapshot(vec![class("C"), named_method("b")]);
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
    let findings = run("NAMED_PARAMETER_RENAMED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.m");
}

#[test]
fn a_named_parameter_that_becomes_positional_at_its_position_is_renamed() {
    let old = snapshot(vec![class("C"), named_method("a")]);
    let mut positional = method("C", "m", &[("x", "int", false)], None);
    positional.signature.as_mut().unwrap().params[0].kind = ParamKind::Positional;
    let new = snapshot(vec![class("C"), positional]);
    assert_eq!(run("NAMED_PARAMETER_RENAMED", &old, &new).len(), 1);
}

#[test]
fn a_named_parameter_that_keeps_its_name_is_not_renamed() {
    let old = snapshot(vec![class("C"), named_method("a")]);
    let new = snapshot(vec![class("C"), named_method("a")]);
    assert!(run("NAMED_PARAMETER_RENAMED", &old, &new).is_empty());
}

#[test]
fn a_named_parameter_removed_with_no_parameter_at_its_position_is_not_renamed() {
    let old = snapshot(vec![class("C"), named_method("a")]);
    let new = snapshot(vec![class("C"), method("C", "m", &[], None)]);
    assert!(run("NAMED_PARAMETER_RENAMED", &old, &new).is_empty());
    assert_eq!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn renaming_a_positional_parameter_in_place_is_not_a_required_addition() {
    let old = snapshot(vec![
        class("C"),
        method("C", "m", &[("image", "Object", false)], None),
    ]);
    let new = snapshot(vec![
        class("C"),
        method("C", "m", &[("ref", "Object", false)], None),
    ]);
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn inserting_a_required_positional_parameter_is_still_a_required_addition() {
    let old = snapshot(vec![
        class("C"),
        method("C", "m", &[("a", "int", false)], None),
    ]);
    let new = snapshot(vec![
        class("C"),
        method("C", "m", &[("x", "int", false), ("a", "int", false)], None),
    ]);
    let findings = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public pkg.C.m gained the required parameter x"
    );
}
