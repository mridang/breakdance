//! Associated types: a protocol that gains one, or whose one gains a bound, breaks every type that
//! conforms to it.

use crate::common::{lib_module, lib_page, page_findings, tokens};

/// `protocol P` with the associated types in `items`, each written as its tokens after the name.
fn protocol(items: &[(&str, &[(&str, &str)])]) -> Vec<String> {
    let owner = tokens(&[("keyword", "protocol"), ("text", " "), ("identifier", "P")]);
    let mut pages = vec![lib_module(), lib_page(&["P"], "Protocol", &owner)];
    for (name, tail) in items {
        let head = [
            ("keyword", "associatedtype"),
            ("text", " "),
            ("identifier", name),
        ];
        let declaration = tokens(&[&head[..], tail].concat());
        pages.push(lib_page(&["P", name], "Associated Type", &declaration));
    }
    pages
}

const HASHABLE: &[(&str, &str)] = &[("text", " : "), ("typeIdentifier", "Hashable")];
const HASHABLE_CODABLE: &[(&str, &str)] = &[
    ("text", " : "),
    ("typeIdentifier", "Hashable"),
    ("text", ", "),
    ("typeIdentifier", "Codable"),
];
const DEFAULT: &[(&str, &str)] = &[("text", " = "), ("typeIdentifier", "Int")];

fn rows(old: &[String], new: &[String]) -> Vec<(&'static str, String)> {
    let found = page_findings(old, new);
    found.into_iter().map(|f| (f.rule, f.facts.name)).collect()
}

#[test]
fn a_protocol_that_gains_an_associated_type_gives_one_finding() {
    let found = rows(&protocol(&[]), &protocol(&[("Item", &[])]));
    assert_eq!(found, [("PROTOCOL_REQUIREMENT_ADDED", "Item".to_string())]);
}

#[test]
fn a_protocol_that_gains_an_associated_type_with_a_default_gives_no_finding() {
    assert!(rows(&protocol(&[]), &protocol(&[("Item", DEFAULT)])).is_empty());
}

#[test]
fn an_associated_type_that_gains_a_bound_gives_one_finding() {
    let found = rows(
        &protocol(&[("Item", &[])]),
        &protocol(&[("Item", HASHABLE)]),
    );
    assert_eq!(
        found,
        [("ASSOCIATED_TYPE_CONSTRAINT_ADDED", "Item".to_string())]
    );
}

#[test]
fn a_finding_for_a_new_bound_names_the_bound() {
    let old = protocol(&[("Item", HASHABLE)]);
    let finding = page_findings(&old, &protocol(&[("Item", HASHABLE_CODABLE)])).remove(0);
    assert_eq!(
        finding.message,
        "The generic parameters of the type alias Item changed from (none) to Item: Codable. Code that uses the old form fails."
    );
}

#[test]
fn an_associated_type_that_keeps_or_drops_a_bound_gives_no_finding() {
    assert!(
        rows(
            &protocol(&[("Item", HASHABLE)]),
            &protocol(&[("Item", HASHABLE)])
        )
        .is_empty()
    );
    assert!(
        rows(
            &protocol(&[("Item", HASHABLE)]),
            &protocol(&[("Item", &[])])
        )
        .is_empty()
    );
}
