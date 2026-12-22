//! The enum case rule: a public enum gains a case that the old snapshot did not have.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Kind;

const SLOW: &str = "DemoLib.Mode.slow";

#[test]
fn a_new_case_on_a_public_enum_gives_one_finding_naming_the_enum() {
    let old = with_enum_case();
    let new = add(
        with_enum_case(),
        "DemoLib.Response.status",
        SLOW,
        "slow",
        Kind::EnumCase,
        Some(MODE),
    );
    let finding = only(run("ENUM_CASE_ADDED", &old, &new));
    assert_eq!(finding.facts.code, Code::MemberAdded);
    assert_eq!(finding.facts.kind, "enum_case");
    assert_eq!(finding.facts.name, "slow");
    assert_eq!(finding.facts.owner.as_deref(), Some(MODE));
    assert_eq!(finding.facts.namespace.as_deref(), Some("DemoLib"));
}

fn payload_enum(case: &str, name: &str, conforms: &[&str]) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let entries: String = conforms
        .iter()
        .map(|c| format!("<li class='relationships-item'>{c}</li>"))
        .collect();
    let section = format!(
        "<section class='contenttable-section'><h3 class='contenttable-title'>Conforms To</h3>\
        <ul>{entries}</ul></section>"
    );
    let declaration = tokens(&[
        ("keyword", "enum"),
        ("text", " "),
        ("identifier", "Payload"),
    ]);
    let owner = lib_page(
        &["Payload"],
        "Enumeration",
        &format!("{declaration}{section}"),
    );
    let member = lib_page(
        &["Payload", name],
        "Case",
        &tokens(&[("keyword", "case"), ("text", " "), ("identifier", case)]),
    );
    vec![lib_module(), owner, member]
}

fn rules_of(old: &[String], new: &[String]) -> Vec<&'static str> {
    crate::common::page_findings(old, new)
        .into_iter()
        .map(|f| f.rule)
        .collect()
}

const FREE: [&str; 2] = ["Swift.Equatable", "Swift.Hashable"];

#[test]
fn a_case_that_gains_an_associated_value_gives_one_finding() {
    let old = payload_enum("a", "a", &FREE);
    let new = payload_enum("a(Int)", "a(_:)", &[]);
    assert_eq!(rules_of(&old, &new), ["OBJECT_DECLARATION_REMOVED"]);
}

#[test]
fn a_case_that_is_removed_while_the_enum_loses_hashable_is_still_reported_twice() {
    let old = payload_enum("a", "a", &FREE);
    let new = payload_enum("b", "b", &["Swift.Equatable"]);
    let rules = rules_of(&old, &new);
    assert!(rules.contains(&"OBJECT_DECLARATION_REMOVED"));
    assert!(rules.contains(&"TYPE_SUPERTYPE_REMOVED"));
}

#[test]
fn an_enum_that_loses_a_conformance_with_no_case_change_is_still_reported() {
    let old = payload_enum("a", "a", &FREE);
    let new = payload_enum("a", "a", &["Swift.Equatable"]);
    assert_eq!(rules_of(&old, &new), ["TYPE_SUPERTYPE_REMOVED"]);
}

#[test]
fn an_added_case_with_a_new_name_is_still_reported() {
    let old = payload_enum("a", "a", &FREE);
    let mut new = payload_enum("a", "a", &FREE);
    new.extend(payload_enum("b(Int)", "b(_:)", &FREE).into_iter().skip(2));
    assert_eq!(rules_of(&old, &new), ["ENUM_CASE_ADDED"]);
}
