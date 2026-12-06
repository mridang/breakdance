//! Public API breakage rules: rule order, removed and added parameters, and added interface
//! methods.

use super::*;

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
