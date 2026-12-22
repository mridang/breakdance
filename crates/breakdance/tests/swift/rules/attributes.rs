//! The attributes a caller sees: a function that gains a global actor, or a property that loses its
//! wrapper, breaks callers; the attributes that only guide the compiler change nothing.

use crate::common::{lib_module, lib_page, page_findings, tokens};
use breakdance::ir::taxonomy::Code;

/// `func f()` with `attributes` written before it, each on a line of its own.
fn func(attributes: &[&str]) -> Vec<String> {
    let written = attributes
        .iter()
        .flat_map(|a| [("attribute", *a), ("text", "\n")]);
    let tail = [
        ("keyword", "func"),
        ("text", " "),
        ("identifier", "f"),
        ("text", "()"),
    ];
    let declaration = tokens(&written.chain(tail).collect::<Vec<_>>());
    vec![lib_module(), lib_page(&["f()"], "Function", &declaration)]
}

/// `var value: Int` of a structure, with the property wrapper `wrapper` written before it.
fn property(wrapper: Option<&str>) -> Vec<String> {
    let written = wrapper
        .into_iter()
        .flat_map(|w| [("attribute", w), ("text", "\n")]);
    let tail = [
        ("keyword", "var"),
        ("text", " "),
        ("identifier", "value"),
        ("text", ": "),
        ("typeIdentifier", "Int"),
    ];
    let declaration = tokens(&written.chain(tail).collect::<Vec<_>>());
    let owner = tokens(&[("keyword", "struct"), ("text", " "), ("identifier", "W")]);
    vec![
        lib_module(),
        lib_page(&["W"], "Structure", &owner),
        lib_page(&["W", "value"], "Instance Property", &declaration),
    ]
}

/// The rule and the modifier of each finding.
fn rows(old: &[String], new: &[String]) -> Vec<(&'static str, Option<String>)> {
    let found = page_findings(old, new);
    found
        .into_iter()
        .map(|f| (f.rule, f.facts.modifier))
        .collect()
}

#[test]
fn a_function_that_gains_main_actor_gives_one_finding() {
    let found = page_findings(&func(&[]), &func(&["@MainActor"]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "API_CHANGED");
    assert_eq!(found[0].facts.code, Code::ModifierAdded);
    assert_eq!(found[0].facts.modifier.as_deref(), Some("@MainActor"));
    assert_eq!(found[0].message, "The function f is now @MainActor.");
}

#[test]
fn a_function_that_loses_or_keeps_main_actor_gives_no_finding() {
    assert!(rows(&func(&["@MainActor"]), &func(&[])).is_empty());
    assert!(rows(&func(&["@MainActor"]), &func(&["@MainActor"])).is_empty());
}

#[test]
fn a_property_that_loses_its_wrapper_gives_one_finding() {
    let found = rows(&property(Some("@Wrapped")), &property(None));
    assert_eq!(found, [("API_CHANGED", Some("@Wrapped".to_string()))]);
}

#[test]
fn a_property_that_gains_a_wrapper_gives_no_finding() {
    assert!(rows(&property(None), &property(Some("@Wrapped"))).is_empty());
}

#[test]
fn an_attribute_that_only_guides_the_compiler_gives_no_finding() {
    for attribute in [
        "@available",
        "@inlinable",
        "@objc",
        "@_spi",
        "@discardableResult",
    ] {
        assert!(
            rows(&func(&[]), &func(&[attribute])).is_empty(),
            "{attribute}"
        );
        assert!(
            rows(&func(&[attribute]), &func(&[])).is_empty(),
            "{attribute}"
        );
    }
}
