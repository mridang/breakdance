//! Public API breakage rules: rule order, removed and added parameters, and added interface
//! methods.

use super::interfaces::package_page;
use super::*;
use crate::common::html_findings;
use breakdance::ir::rule::Severity;

#[test]
fn the_rules_are_the_apidiff_breakages_in_order() {
    let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    assert_eq!(
        ids,
        [
            "OBJECT_DECLARATION_REMOVED",
            "OBJECT_KIND_CHANGED",
            "MEMBER_TYPE_CHANGED",
            "CONSTANT_VALUE_CHANGED",
            "PARAMETER_TYPE_CHANGED",
            "PARAMETER_DECLARATION_REMOVED",
            "PARAMETER_REQUIRED_ADDED",
            "RETURN_TYPE_CHANGED",
            "TYPE_INTERFACE_REMOVED",
            "INTERFACE_METHOD_ADDED",
        ]
    );
}

#[test]
fn a_parameter_dropped_from_a_public_function_is_flagged() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int"), ("b", "string")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let findings = run("PARAMETER_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.F removed parameter b: string"
    );
}

#[test]
fn a_parameter_added_to_a_public_function_is_flagged_as_required() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int"), ("b", "string")],
        None,
    )]);
    let findings = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.F added required parameter b: string"
    );
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn an_exported_method_added_to_a_public_interface_is_flagged() {
    let interface = |methods: &[&str]| {
        let mut out = vec![make_symbol(
            "example.com/lib.I",
            Kind::Interface,
            Some("example.com/lib"),
        )];
        for m in methods {
            out.push(make_symbol(
                &format!("example.com/lib.I.{m}"),
                Kind::Method,
                Some("example.com/lib.I"),
            ));
        }
        out
    };
    let old = make_snapshot(interface(&["M"]));
    let new = make_snapshot(interface(&["M", "N"]));
    let findings = run("INTERFACE_METHOD_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "example.com/lib.I");
    assert_eq!(
        findings[0].message,
        "public example.com/lib.I gained method N"
    );
}

/// A type parameter whose constraint widens from `comparable` to `any` keeps every caller working,
/// so it is not flagged.
#[test]
fn a_widened_type_parameter_constraint_is_not_flagged() {
    let page = |constraint: &str| {
        package_page(
            "example.com/apidiff_generic",
            &format!(
                r##"<h3 id="Pick" data-kind="function"><span>func Pick</span></h3>
<div class="Documentation-declaration"><pre>func Pick[T {constraint}](xs []T) T</pre></div>"##
            ),
        )
    };
    let findings = html_findings(&[&page("comparable")], &[&page("any")]);
    assert!(
        findings.iter().all(|f| f.severity != Severity::Breaking),
        "{findings:?}"
    );
}

/// A type parameter whose constraint narrows from `any` to `comparable` still breaks its callers.
#[test]
fn a_narrowed_type_parameter_constraint_is_flagged() {
    let page = |constraint: &str| {
        package_page(
            "example.com/apidiff_generic",
            &format!(
                r##"<h3 id="Pick" data-kind="function"><span>func Pick</span></h3>
<div class="Documentation-declaration"><pre>func Pick[T {constraint}](xs []T) T</pre></div>"##
            ),
        )
    };
    let findings = html_findings(&[&page("any")], &[&page("comparable")]);
    assert!(
        findings.iter().any(|f| f.severity == Severity::Breaking),
        "{findings:?}"
    );
}

