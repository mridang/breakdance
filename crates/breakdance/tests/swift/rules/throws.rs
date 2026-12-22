//! The throws rule: a public callable starts to throw, or throws another type, so its callers must
//! handle an error they did not before.

use crate::common::{html_findings, lib_module, lib_page, tokens};
use breakdance::ir::taxonomy::Code;

/// `func f()` with the `tail` tokens after its parameter list.
fn func(tail: &[(&str, &str)]) -> Vec<String> {
    let head = [
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "f"),
        ("text", "()"),
    ];
    let declaration = tokens(&[&head[..], tail].concat());
    vec![lib_module(), lib_page(&["f()"], "Function", &declaration)]
}

/// The findings of a change between two `func f()` declarations.
fn rows(old: &[(&str, &str)], new: &[(&str, &str)]) -> Vec<(&'static str, String)> {
    let (old, new) = (func(old), func(new));
    let (old, new): (Vec<&str>, Vec<&str>) = (
        old.iter().map(String::as_str).collect(),
        new.iter().map(String::as_str).collect(),
    );
    html_findings(&old, &new)
        .into_iter()
        .map(|f| (f.rule, f.facts.after.unwrap_or_default()))
        .collect()
}

const THROWS: &[(&str, &str)] = &[("text", " "), ("keyword", "throws")];

/// `throws(E)`.
fn typed(name: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("text", " "),
        ("keyword", "throws"),
        ("text", "("),
        ("typeIdentifier", name),
        ("text", ")"),
    ]
}

#[test]
fn a_function_that_starts_to_throw_gives_one_finding() {
    let found = rows(&[], THROWS);
    assert_eq!(found, [("CALLABLE_THROWS_ADDED", "any Error".to_string())]);
}

#[test]
fn a_finding_for_a_new_throws_says_what_callers_must_do() {
    let (old, new) = (func(&[]), func(THROWS));
    let (old, new): (Vec<&str>, Vec<&str>) = (
        old.iter().map(String::as_str).collect(),
        new.iter().map(String::as_str).collect(),
    );
    let finding = html_findings(&old, &new).remove(0);
    assert_eq!(finding.facts.code, Code::ErrorAdded);
    assert_eq!(
        finding.message,
        "The function f can now throw any Error. Callers must handle it."
    );
}

#[test]
fn a_function_that_throws_another_type_gives_one_finding() {
    let found = rows(&typed("MyError"), &typed("OtherError"));
    assert_eq!(found, [("CALLABLE_THROWS_ADDED", "OtherError".to_string())]);
}

#[test]
fn a_function_that_starts_to_throw_a_typed_error_gives_one_finding() {
    let found = rows(&[], &typed("MyError"));
    assert_eq!(found, [("CALLABLE_THROWS_ADDED", "MyError".to_string())]);
}

#[test]
fn a_function_that_throws_a_narrower_type_or_stops_throwing_gives_no_throws_finding() {
    let rule =
        |found: Vec<(&str, String)>| found.iter().any(|(r, _)| *r == "CALLABLE_THROWS_ADDED");
    assert!(!rule(rows(THROWS, &typed("MyError"))));
    assert!(!rule(rows(&typed("MyError"), &typed("MyError"))));
    assert!(!rule(rows(THROWS, &[])));
    assert!(!rule(rows(THROWS, THROWS)));
}

#[test]
fn a_function_that_widens_typed_throws_to_any_error_gives_one_finding() {
    let found = rows(&typed("MyError"), THROWS);
    assert_eq!(found, [("CALLABLE_THROWS_ADDED", "any Error".to_string())]);
}
