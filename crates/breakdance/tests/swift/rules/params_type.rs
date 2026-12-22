//! The parameter type rule: a parameter of a public callable changes its written type.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

const INIT: &str = "DemoLib.Client.init(transport:)";

#[test]
fn a_changed_parameter_type_gives_one_finding_with_both_types() {
    let old = base();
    let mut new = base();
    sym(&mut new, INIT).signature.as_mut().unwrap().params[0].ty = Some(ty("String"));
    let finding = only(run("PARAMETER_TYPE_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::ParameterTypeChanged);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.name, "init");
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("any Transport"));
    assert_eq!(finding.facts.after.as_deref(), Some("String"));
}

const COUNT: &str = "DemoLib.Count";

fn with_alias(snap: breakdance::model::Snapshot, target: &str) -> breakdance::model::Snapshot {
    let mut snap = add(
        snap,
        "DemoLib.Response",
        COUNT,
        "Count",
        breakdance::model::Kind::TypeAlias,
        None,
    );
    sym(&mut snap, COUNT).ty = Some(ty(target));
    snap
}

fn with_param_type(
    mut snap: breakdance::model::Snapshot,
    text: &str,
) -> breakdance::model::Snapshot {
    sym(&mut snap, INIT).signature.as_mut().unwrap().params[0].ty = Some(ty(text));
    snap
}

#[test]
fn a_parameter_spelled_through_an_alias_of_the_same_type_gives_no_finding() {
    let old = with_param_type(with_alias(base(), "Int"), "Int");
    let new = with_param_type(with_alias(base(), "Int"), "Count");
    assert!(run("PARAMETER_TYPE_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_parameter_changed_to_an_alias_of_another_type_gives_one_finding() {
    let old = with_param_type(with_alias(base(), "String"), "Int");
    let new = with_param_type(with_alias(base(), "String"), "Count");
    only(run("PARAMETER_TYPE_CHANGED", &old, &new));
}

#[test]
fn a_dictionary_or_optional_in_another_spelling_gives_no_finding() {
    for (was, now) in [
        ("[String: Int]", "Dictionary<String, Int>"),
        ("Optional<Int>", "Int?"),
    ] {
        let old = with_param_type(base(), was);
        let new = with_param_type(base(), now);
        assert!(
            run("PARAMETER_TYPE_CHANGED", &old, &new).is_empty(),
            "{was}"
        );
    }
}

#[test]
fn a_dictionary_with_another_value_type_still_gives_one_finding() {
    let old = with_param_type(base(), "[String: Int]");
    let new = with_param_type(base(), "Dictionary<String, Double>");
    only(run("PARAMETER_TYPE_CHANGED", &old, &new));
}

#[test]
fn spellings_of_one_function_or_composition_type_give_no_finding() {
    for (was, now) in [
        ("(Int) -> Void", "(_ x: Int) -> Void"),
        ("() -> Void", "() -> ()"),
        (
            "CustomStringConvertible & Sendable",
            "Sendable & CustomStringConvertible",
        ),
    ] {
        let old = with_param_type(base(), was);
        let new = with_param_type(base(), now);
        assert!(
            run("PARAMETER_TYPE_CHANGED", &old, &new).is_empty(),
            "{was}"
        );
    }
}

#[test]
fn a_function_or_composition_type_that_really_changes_still_gives_one_finding() {
    for (was, now) in [
        ("(Int) -> Void", "(_ x: String) -> Void"),
        ("() -> Void", "() -> Int"),
        ("(x: Int, y: Int)", "(a: Int, b: Int)"),
        ("CustomStringConvertible & Sendable", "Sendable & Hashable"),
    ] {
        let old = with_param_type(base(), was);
        let new = with_param_type(base(), now);
        only(run("PARAMETER_TYPE_CHANGED", &old, &new));
    }
}

fn error_function(parameter: &str) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let declaration = tokens(&[
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "take"),
        ("text", "("),
        ("externalParam", "_"),
        ("text", " "),
        ("internalParam", "e"),
        ("text", ": "),
        ("text", parameter),
        ("text", ")"),
    ]);
    vec![
        lib_module(),
        lib_page(&["take(_:)"], "Function", &declaration),
    ]
}

#[test]
fn a_parameter_that_gains_the_any_keyword_gives_no_finding_from_the_rendered_pages() {
    let found =
        crate::common::page_findings(&error_function("Error"), &error_function("any Error"));
    assert!(
        found.is_empty(),
        "{:?}",
        found.iter().map(|f| &f.message).collect::<Vec<_>>()
    );
}

#[test]
fn a_parameter_that_gains_any_and_another_protocol_is_still_reported_from_the_rendered_pages() {
    let found =
        crate::common::page_findings(&error_function("Error"), &error_function("any Equatable"));
    assert!(!found.is_empty());
}
