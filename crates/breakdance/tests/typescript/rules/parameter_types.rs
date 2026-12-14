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
