//! The static rules: a method or property gains or loses `static`, so the way it is called changes.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

const HEADERS: &str = "DemoLib.Client.headers()";

#[test]
fn an_instance_method_that_becomes_static_gives_one_finding() {
    let new = with_modifiers(base(), HEADERS, &["static"]);
    let finding = only(run("MEMBER_STATIC_ADDED", &base(), &new));
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("static"));
    assert_eq!(finding.facts.impact.as_str(), "callers");
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "headers");
    assert_eq!(finding.facts.owner.as_deref(), Some("DemoLib.Client"));
}

#[test]
fn a_static_method_that_becomes_an_instance_member_gives_one_finding() {
    let old = with_modifiers(base(), HEADERS, &["static"]);
    let finding = only(run("MEMBER_STATIC_REMOVED", &old, &base()));
    assert_eq!(finding.facts.code, Code::ModifierRemoved);
    assert_eq!(finding.facts.modifier.as_deref(), Some("static"));
    assert_eq!(finding.facts.impact.as_str(), "callers");
    assert_eq!(finding.facts.name, "headers");
}

/// A class `C` with the type method `m()`, whose first keyword is `keyword`.
fn type_method(keyword: &str) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let owner = tokens(&[("keyword", "class"), ("text", " "), ("identifier", "C")]);
    let declaration = tokens(&[
        ("keyword", keyword),
        ("text", " "),
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "m"),
        ("text", "()"),
    ]);
    vec![
        lib_module(),
        lib_page(&["C"], "Class", &owner),
        lib_page(&["C", "m()"], "Type Method", &declaration),
    ]
}

fn pages_rows(old: &[String], new: &[String]) -> Vec<(&'static str, String)> {
    let found = crate::common::page_findings(old, new);
    found.into_iter().map(|f| (f.rule, f.message)).collect()
}

#[test]
fn a_static_method_that_becomes_a_class_method_gives_no_finding() {
    assert_eq!(
        pages_rows(&type_method("static"), &type_method("class")),
        []
    );
}

#[test]
fn a_class_method_that_becomes_a_static_method_gives_one_finding() {
    let found = pages_rows(&type_method("class"), &type_method("static"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "API_CHANGED");
    assert_eq!(found[0].1, "The method m is no longer class.");
}

#[test]
fn a_static_method_that_becomes_an_instance_method_is_still_reported() {
    use crate::common::{lib_module, lib_page, tokens};
    let owner = tokens(&[("keyword", "class"), ("text", " "), ("identifier", "C")]);
    let declaration = tokens(&[
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "m"),
        ("text", "()"),
    ]);
    let instance = vec![
        lib_module(),
        lib_page(&["C"], "Class", &owner),
        lib_page(&["C", "m()"], "Instance Method", &declaration),
    ];
    let found = pages_rows(&type_method("static"), &instance);
    assert!(!found.is_empty(), "{found:?}");
}
