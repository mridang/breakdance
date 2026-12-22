//! TypeScript rule tests: parameter types.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;

#[test]
fn parameter_changed_type_reports_the_old_and_new_text() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false)],
        None,
    ));
    let new = client(callable(
        Some("Client"),
        "send",
        &[("payload", "number", false)],
        None,
    ));
    let findings = run(&ParameterTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Client"));
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("payload"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("string"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("number"));
    assert_eq!(
        findings[0].message,
        "The parameter payload of the method send changed from string to number. Code written for the old type can fail."
    );
}

#[test]
fn parameter_changed_type_ignores_a_widening() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false)],
        None,
    ));
    let new = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string | number", false)],
        None,
    ));
    assert!(run(&ParameterTypeChanged, &old, &new).is_empty());
}

#[test]
fn parameter_changed_type_reports_a_boolean_narrowed_to_true() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("retry", "boolean", false)],
        None,
    ));
    let new = client(callable(
        Some("Client"),
        "send",
        &[("retry", "true", false)],
        None,
    ));
    assert_eq!(run(&ParameterTypeChanged, &old, &new).len(), 1);
}

fn takes(ty: &str) -> breakdance::model::Snapshot {
    client(callable(
        Some("Client"),
        "send",
        &[("items", ty, false)],
        None,
    ))
}

#[test]
fn a_parameter_widened_to_a_readonly_array_is_not_reported() {
    for (old, new) in [
        ("string[]", "readonly string[]"),
        ("Array<string>", "ReadonlyArray<string>"),
    ] {
        assert!(run(&ParameterTypeChanged, &takes(old), &takes(new)).is_empty());
    }
}

#[test]
fn a_parameter_narrowed_from_a_readonly_array_is_reported() {
    for (old, new) in [
        ("readonly string[]", "string[]"),
        ("string[]", "readonly number[]"),
    ] {
        assert_eq!(
            run(&ParameterTypeChanged, &takes(old), &takes(new)).len(),
            1
        );
    }
}

#[test]
fn a_tuple_parameter_whose_last_element_becomes_optional_is_not_reported() {
    let at = |ty: &str| {
        snapshot(vec![callable(
            None,
            "pair",
            &[("t", ty, false)],
            Some("void"),
        )])
    };
    let old = at("[string, number]");
    assert!(run(&ParameterTypeChanged, &old, &at("[string, number?]")).is_empty());
}

#[test]
fn a_tuple_parameter_whose_last_element_becomes_required_is_reported() {
    let at = |ty: &str| {
        snapshot(vec![callable(
            None,
            "pair",
            &[("t", ty, false)],
            Some("void"),
        )])
    };
    let old = at("[string, number?]");
    assert_eq!(
        run(&ParameterTypeChanged, &old, &at("[string, number]")).len(),
        1
    );
}

#[test]
fn an_object_parameter_that_gains_an_optional_member_is_not_reported() {
    let at = |ty: &str| {
        snapshot(vec![callable(
            None,
            "widen",
            &[("o", ty, false)],
            Some("void"),
        )])
    };
    let old = at("{ a: number }");
    assert!(
        run(
            &ParameterTypeChanged,
            &old,
            &at("{ a: number; b?: number }")
        )
        .is_empty()
    );
}

#[test]
fn an_object_parameter_that_gains_a_required_member_is_reported() {
    let at = |ty: &str| {
        snapshot(vec![callable(
            None,
            "widen",
            &[("o", ty, false)],
            Some("void"),
        )])
    };
    let old = at("{ a: number }");
    assert_eq!(
        run(&ParameterTypeChanged, &old, &at("{ a: number; b: number }")).len(),
        1
    );
}

#[test]
fn an_object_parameter_that_loses_an_optional_member_is_reported() {
    let at = |ty: &str| {
        snapshot(vec![callable(
            None,
            "widen",
            &[("o", ty, false)],
            Some("void"),
        )])
    };
    let old = at("{ a: number; b?: number }");
    assert_eq!(
        run(&ParameterTypeChanged, &old, &at("{ a: number }")).len(),
        1
    );
}

#[test]
fn a_parameter_respelled_between_a_record_and_an_index_signature_is_not_reported() {
    for (old, new) in [
        ("Record<string, number>", "{ [key: string]: number }"),
        ("{ [key: string]: number }", "Record<string, number>"),
    ] {
        assert!(run(&ParameterTypeChanged, &takes(old), &takes(new)).is_empty());
    }
}

#[test]
fn a_record_parameter_whose_value_type_changes_is_reported() {
    for (old, new) in [
        ("Record<string, number>", "{ [key: string]: string }"),
        ("Record<string, number>", "Record<string, string>"),
        ("{ [key: string]: number }", "Record<string, string>"),
    ] {
        assert_eq!(
            run(&ParameterTypeChanged, &takes(old), &takes(new)).len(),
            1
        );
    }
}
