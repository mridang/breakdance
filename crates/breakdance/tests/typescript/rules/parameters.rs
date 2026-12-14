//! TypeScript rule tests: parameters.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;

#[test]
fn parameter_removed_reports_the_dropped_position() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false), ("retries", "number", false)],
        None,
    ));
    let new = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false)],
        None,
    ));
    let findings = run(&ParameterDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Client.send");
    assert_eq!(findings[0].facts.code, Code::ParameterRemoved);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Client"));
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("retries"));
    assert_eq!(
        findings[0].message,
        "The parameter retries of the method send was removed. Calls that pass it fail."
    );
}

#[test]
fn parameter_added_required_reports_a_new_required_position() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false)],
        None,
    ));
    let new = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false), ("retries", "number", false)],
        None,
    ));
    let findings = run(&ParameterRequiredAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterAdded);
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("retries"));
    assert_eq!(
        findings[0].message,
        "The method send has a new parameter retries. Calls written for the old signature can fail."
    );
}

#[test]
fn parameter_added_optional_gives_no_finding() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false)],
        None,
    ));
    let new = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false), ("retries", "number", true)],
        None,
    ));
    assert!(run(&ParameterRequiredAdded, &old, &new).is_empty());
}

#[test]
fn parameter_changed_required_reports_an_optional_one_made_required() {
    let old = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false), ("retries", "number", true)],
        None,
    ));
    let new = client(callable(
        Some("Client"),
        "send",
        &[("payload", "string", false), ("retries", "number", false)],
        None,
    ));
    let findings = run(&ParameterRequiredChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ParameterMadeRequired);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("retries"));
    assert_eq!(
        findings[0].message,
        "The parameter retries of the method send is now required. Calls without it fail."
    );
}
