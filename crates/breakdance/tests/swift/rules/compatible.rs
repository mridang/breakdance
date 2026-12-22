//! Changes that leave every existing caller working: a looser constraint, a method that is no
//! longer `mutating`, a `let` that becomes `var` and an enum that becomes `indirect`.

use crate::common::{lib_module, lib_page, page_findings, tokens};

/// The rule and the kind of each finding of a change.
fn rows(old: &[String], new: &[String]) -> Vec<(&'static str, String)> {
    let found = page_findings(old, new);
    found.into_iter().map(|f| (f.rule, f.facts.name)).collect()
}

/// A structure `W` with one member page.
fn member(eyebrow: &str, title: &str, declaration: &[(&str, &str)]) -> Vec<String> {
    let owner = tokens(&[("keyword", "struct"), ("text", " "), ("identifier", "W")]);
    vec![
        lib_module(),
        lib_page(&["W"], "Structure", &owner),
        lib_page(&["W", title], eyebrow, &tokens(declaration)),
    ]
}

/// `[mutating] func m()` of a structure.
fn method(mutating: bool) -> Vec<String> {
    let word: &[(&str, &str)] = if mutating {
        &[("keyword", "mutating"), ("text", " ")]
    } else {
        &[]
    };
    let tail = [
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "m"),
        ("text", "()"),
    ];
    member("Instance Method", "m()", &[word, &tail[..]].concat())
}

#[test]
fn a_method_that_stops_being_mutating_gives_no_finding() {
    assert!(rows(&method(true), &method(false)).is_empty());
}

#[test]
fn a_method_that_becomes_mutating_gives_one_finding() {
    let found = rows(&method(false), &method(true));
    assert_eq!(found, [("API_CHANGED", "m".to_string())]);
}

/// The protocol `P` with the requirement `m()`, which is `mutating` when `mutating` is set.
fn requirement(mutating: bool) -> Vec<String> {
    let owner = tokens(&[("keyword", "protocol"), ("text", " "), ("identifier", "P")]);
    let word: &[(&str, &str)] = if mutating {
        &[("keyword", "mutating"), ("text", " ")]
    } else {
        &[]
    };
    let tail = [
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "m"),
        ("text", "()"),
    ];
    vec![
        lib_module(),
        lib_page(&["P"], "Protocol", &owner),
        lib_page(
            &["P", "m()"],
            "Instance Method",
            &tokens(&[word, &tail[..]].concat()),
        ),
    ]
}

#[test]
fn a_protocol_requirement_that_stops_being_mutating_gives_one_finding() {
    let found = rows(&requirement(true), &requirement(false));
    assert_eq!(found, [("API_CHANGED", "m".to_string())]);
}

/// `let n: Int` or `var n: Int` of a structure.
fn stored(introducer: &str) -> Vec<String> {
    let declaration = [
        ("keyword", introducer),
        ("text", " "),
        ("identifier", "n"),
        ("text", ": "),
        ("typeIdentifier", "Int"),
    ];
    member("Instance Property", "n", &declaration)
}

#[test]
fn a_constant_property_that_becomes_a_variable_gives_no_finding() {
    assert!(rows(&stored("let"), &stored("var")).is_empty());
}

#[test]
fn a_variable_property_that_becomes_a_constant_gives_one_finding() {
    let found = rows(&stored("var"), &stored("let"));
    assert_eq!(found, [("PROPERTY_READONLY_ADDED", "n".to_string())]);
}

/// `[indirect] enum E`.
fn enumeration(indirect: bool) -> Vec<String> {
    let word: &[(&str, &str)] = if indirect {
        &[("keyword", "indirect"), ("text", " ")]
    } else {
        &[]
    };
    let tail = [("keyword", "enum"), ("text", " "), ("identifier", "E")];
    let declaration = tokens(&[word, &tail[..]].concat());
    vec![lib_module(), lib_page(&["E"], "Enumeration", &declaration)]
}

#[test]
fn an_enumeration_that_becomes_indirect_gives_no_finding() {
    assert!(rows(&enumeration(false), &enumeration(true)).is_empty());
}

/// `func f<T>(_ a: T)` with `bound` as the conformance the `where` clause writes on `T`.
fn generic(bound: Option<&'static str>) -> Vec<String> {
    let head = [
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "f"),
        ("text", "<"),
        ("genericParameter", "T"),
        ("text", ">("),
        ("keyword", "_"),
        ("text", " a: "),
        ("typeIdentifier", "T"),
        ("text", ")"),
    ];
    let clause: Vec<(&str, &str)> = bound
        .into_iter()
        .flat_map(|b| [("text", " where "), ("text", "T : "), ("typeIdentifier", b)])
        .collect();
    let declaration = tokens(&[&head[..], &clause[..]].concat());
    vec![lib_module(), lib_page(&["f(_:)"], "Function", &declaration)]
}

#[test]
fn a_constraint_that_is_removed_gives_no_finding() {
    assert!(rows(&generic(Some("Equatable")), &generic(None)).is_empty());
}

#[test]
fn a_constraint_that_is_added_gives_one_finding() {
    let found = rows(&generic(None), &generic(Some("Equatable")));
    assert_eq!(found, [("GENERIC_CONSTRAINT_ADDED", "f".to_string())]);
}

#[test]
fn a_constraint_that_is_swapped_gives_one_finding() {
    let found = rows(&generic(Some("Equatable")), &generic(Some("Hashable")));
    assert_eq!(found, [("GENERIC_CONSTRAINT_ADDED", "f".to_string())]);
}

#[test]
fn a_constraint_loosened_to_a_protocol_it_refines_gives_no_finding() {
    assert!(rows(&generic(Some("Hashable")), &generic(Some("Equatable"))).is_empty());
    assert!(rows(&generic(Some("Comparable")), &generic(Some("Equatable"))).is_empty());
}

#[test]
fn a_constraint_tightened_to_a_protocol_that_refines_it_gives_one_finding() {
    let found = rows(&generic(Some("Equatable")), &generic(Some("Hashable")));
    assert_eq!(found, [("GENERIC_CONSTRAINT_ADDED", "f".to_string())]);
}

#[test]
fn a_constraint_swapped_for_an_unrelated_protocol_gives_one_finding() {
    let found = rows(&generic(Some("Hashable")), &generic(Some("Comparable")));
    assert_eq!(found, [("GENERIC_CONSTRAINT_ADDED", "f".to_string())]);
}
