//! TypeScript rule tests: parameters.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::parameters::*;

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
    let findings = run(&ParameterRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Client.send");
    assert_eq!(
        findings[0].message,
        "Client.send parameter retries was removed"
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
    let findings = run(&ParameterAddedRequired, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "Client.send gained required parameter retries"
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
    assert!(run(&ParameterAddedRequired, &old, &new).is_empty());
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
    let findings = run(&ParameterChangedRequired, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "Client.send parameter retries became required"
    );
}
