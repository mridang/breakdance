//! Parameter type rules: narrowing and widening, dynamic, record shapes and default values.

use super::*;

#[test]
fn narrowing_a_parameter_is_changed_type_and_widening_is_not() {
    let wide = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
    let findings = run("PARAMETER_TYPE_CHANGED", &wide("String?"), &wide("String"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("String?"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("String"));
    assert!(run("PARAMETER_TYPE_CHANGED", &wide("String"), &wide("String?")).is_empty());
}

#[test]
fn a_parameter_with_dynamic_is_not_graded() {
    let with = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
    assert!(run("PARAMETER_TYPE_CHANGED", &with("dynamic"), &with("String")).is_empty());
}

#[test]
fn a_record_parameter_that_changes_is_changed_type() {
    let with = |t: &str| snapshot(vec![class("C"), method("C", "m", &[("a", t, false)], None)]);
    assert_eq!(
        run(
            "PARAMETER_TYPE_CHANGED",
            &with("(int a)"),
            &with("(int a, int b)")
        )
        .len(),
        1
    );
}

#[test]
fn a_parameter_default_that_changes_is_changed_default() {
    let with_default = |d: &str| {
        let mut m = method("C", "m", &[("a", "int", true)], None);
        m.signature.as_mut().unwrap().params[0].default = Some(d.into());
        snapshot(vec![class("C"), m])
    };
    let findings = run(
        "PARAMETER_DEFAULT_CHANGED",
        &with_default("1"),
        &with_default("2"),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::DefaultChanged);
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("1"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("2"));
    assert!(
        run(
            "PARAMETER_DEFAULT_CHANGED",
            &with_default("1"),
            &with_default("1")
        )
        .is_empty()
    );
}
