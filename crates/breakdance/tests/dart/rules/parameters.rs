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
    assert_eq!(findings[0].facts.code, Code::ParameterRemoved);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "m");
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("b"));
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
    let findings = run("PARAMETER_REQUIRED_ADDED", &old, &required);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterAdded);
    assert_eq!(findings[0].facts.name, "m");
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("b"));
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
        "The parameter a of the method m is now required. Calls without it fail."
    );
    assert_eq!(findings[0].facts.code, Code::ParameterMadeRequired);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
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
        "The parameter a of the method m is now passed as named, not positional. Calls written for the old form can fail."
    );
    assert_eq!(findings[0].facts.code, Code::ParameterPassingChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("positional"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("named"));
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
    let a = findings
        .iter()
        .find(|f| f.facts.parameter.as_deref() == Some("a"));
    let a = a.expect("a moved");
    assert_eq!(a.facts.code, Code::ParameterMoved);
    assert_eq!(a.facts.before.as_deref(), Some("0"));
    assert_eq!(a.facts.after.as_deref(), Some("1"));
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
    assert_eq!(findings[0].facts.code, Code::ParameterRenamed);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "m");
    assert_eq!(findings[0].facts.before.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("b"));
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
        "The method m has a new parameter x. Calls written for the old signature can fail."
    );
}

/// A method `C.m` whose parameters are the required named ones called `names`.
fn required_named_method(names: &[&str]) -> breakdance::model::Symbol {
    let mut m = method("C", "m", &[], None);
    m.signature.as_mut().unwrap().params = names
        .iter()
        .map(|name| param(name, "int", false, ParamKind::KeywordOnly))
        .collect();
    m
}

#[test]
fn renaming_a_required_named_parameter_is_one_finding() {
    let old = snapshot(vec![class("C"), required_named_method(&["alpha"])]);
    let new = snapshot(vec![class("C"), required_named_method(&["beta"])]);
    assert_eq!(run("NAMED_PARAMETER_RENAMED", &old, &new).len(), 1);
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
    let all = checked(&old, &new);
    assert_eq!(about(&all, "pkg.C.m").len(), 1);
}

#[test]
fn adding_a_required_named_parameter_without_removing_one_is_still_an_addition() {
    let old = snapshot(vec![class("C"), required_named_method(&["alpha"])]);
    let new = snapshot(vec![class("C"), required_named_method(&["alpha", "beta"])]);
    let findings = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("beta"));
    assert!(run("NAMED_PARAMETER_RENAMED", &old, &new).is_empty());
}

#[test]
fn renaming_one_required_named_parameter_beside_a_new_one_keeps_the_addition() {
    let old = snapshot(vec![class("C"), required_named_method(&["alpha"])]);
    let new = snapshot(vec![class("C"), required_named_method(&["beta", "gamma"])]);
    let added = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].facts.parameter.as_deref(), Some("gamma"));
    assert_eq!(run("NAMED_PARAMETER_RENAMED", &old, &new).len(), 1);
}

#[test]
fn dropping_one_named_parameter_so_another_moves_up_is_a_removal() {
    let named = |names: &[&str]| {
        let params: Vec<_> = names.iter().map(|name| (*name, "int", false)).collect();
        let mut m = method("C", "m", &params, None);
        for param in &mut m.signature.as_mut().unwrap().params {
            param.kind = ParamKind::KeywordOnly;
        }
        snapshot(vec![class("C"), m])
    };
    let findings = checked(&named(&["a", "b"]), &named(&["b"]));
    let rules: Vec<&str> = findings.iter().map(|f| f.rule).collect();
    assert_eq!(rules, ["PARAMETER_DECLARATION_REMOVED"]);
}
