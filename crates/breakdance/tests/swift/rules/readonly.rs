//! The read-only rule: a public property gains `let`, so writes to it stop compiling.

use super::snapshots::*;
use crate::common::{lib_struct_with, page_findings};
use breakdance::ir::taxonomy::Code;

const STATUS: &str = "DemoLib.Response.status";

#[test]
fn a_property_that_becomes_read_only_gives_one_finding_with_the_modifier() {
    let old = with_modifiers(base(), STATUS, &[]);
    let finding = only(run("PROPERTY_READONLY_ADDED", &old, &base()));
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("read-only"));
    assert_eq!(finding.facts.kind, "property");
    assert_eq!(finding.facts.name, "status");
    assert_eq!(finding.facts.owner.as_deref(), Some("DemoLib.Response"));
}

/// `var count: Int` with the `tail` tokens after its type.
fn count(introducer: &str, tail: &[(&str, &str)]) -> Vec<String> {
    let head = [
        ("keyword", introducer),
        ("text", " "),
        ("identifier", "count"),
        ("text", ": "),
        ("typeIdentifier", "Int"),
    ];
    lib_struct_with("count", "Instance Property", &[&head[..], tail].concat())
}

const GET_SET: &[(&str, &str)] = &[
    ("text", " { "),
    ("keyword", "get"),
    ("keyword", "set"),
    ("text", " }"),
];
const GET: &[(&str, &str)] = &[("text", " { "), ("keyword", "get"), ("text", " }")];

fn readonly_rows(old: &[String], new: &[String]) -> Vec<&'static str> {
    page_findings(old, new)
        .into_iter()
        .map(|f| f.rule)
        .collect()
}

#[test]
fn a_property_that_loses_its_setter_gives_one_finding() {
    let found = readonly_rows(&count("var", GET_SET), &count("var", GET));
    assert_eq!(found, ["PROPERTY_READONLY_ADDED"]);
}

#[test]
fn a_stored_property_that_becomes_get_only_gives_one_finding() {
    let found = readonly_rows(&count("var", &[]), &count("var", GET));
    assert_eq!(found, ["PROPERTY_READONLY_ADDED"]);
}

#[test]
fn a_property_that_gains_or_keeps_its_setter_gives_no_finding() {
    assert!(readonly_rows(&count("var", GET), &count("var", GET_SET)).is_empty());
    assert!(readonly_rows(&count("var", GET), &count("var", GET)).is_empty());
    assert!(readonly_rows(&count("var", GET_SET), &count("var", GET_SET)).is_empty());
}

#[test]
fn a_constant_that_becomes_get_only_gives_no_finding() {
    let found = readonly_rows(&count("let", &[]), &count("var", GET));
    assert!(!found.contains(&"PROPERTY_READONLY_ADDED"), "{found:?}");
}
