//! The conformance rule: a public type stops conforming to a supertype it had.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Supertype;

const CLIENT: &str = "DemoLib.Client";

#[test]
fn a_removed_conformance_gives_one_finding_naming_the_protocol() {
    let mut old = base();
    sym(&mut old, CLIENT).supertypes = vec![Supertype {
        relation: "conforms".into(),
        ty: ty("Swift.Sendable"),
    }];
    let finding = only(run("TYPE_SUPERTYPE_REMOVED", &old, &base()));
    assert_eq!(finding.facts.code, Code::ParentRemoved);
    assert_eq!(finding.facts.kind, "struct");
    assert_eq!(finding.facts.name, "Client");
    assert_eq!(finding.facts.before.as_deref(), Some("Swift.Sendable"));
}

/// `struct S` of the module `Lib` that conforms to the `conforms`, as DocC lists them.
fn struct_conforming_to(conforms: &[&str]) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let entries: String = conforms
        .iter()
        .map(|c| format!("<li class='relationships-item'>{c}</li>"))
        .collect();
    let section = format!(
        "<section class='contenttable-section'><h3 class='contenttable-title'>Conforms To</h3>\
        <ul>{entries}</ul></section>"
    );
    let declaration = tokens(&[("keyword", "struct"), ("text", " "), ("identifier", "S")]);
    let page = lib_page(&["S"], "Structure", &format!("{declaration}{section}"));
    vec![lib_module(), page]
}

/// The conformance each `TYPE_SUPERTYPE_REMOVED` finding names.
fn removed(old: &[&str], new: &[&str]) -> Vec<String> {
    let found =
        crate::common::page_findings(&struct_conforming_to(old), &struct_conforming_to(new));
    found
        .into_iter()
        .filter(|f| f.rule == "TYPE_SUPERTYPE_REMOVED")
        .filter_map(|f| f.facts.before)
        .collect()
}

#[test]
fn losing_actor_gives_one_finding_not_one_per_implied_conformance() {
    let old = [
        "_Concurrency.Actor",
        "Swift.Sendable",
        "Swift.SendableMetatype",
    ];
    assert_eq!(removed(&old, &[]), ["_Concurrency.Actor"]);
}

#[test]
fn losing_sendable_gives_one_finding_not_two() {
    let old = ["Swift.Sendable", "Swift.SendableMetatype"];
    assert_eq!(removed(&old, &[]), ["Swift.Sendable"]);
}

#[test]
fn losing_a_conformance_gives_no_finding_for_the_inferred_copyable_and_escapable() {
    let old = [
        "Swift.Copyable",
        "Swift.CustomStringConvertible",
        "Swift.Escapable",
    ];
    assert_eq!(removed(&old, &[]), ["Swift.CustomStringConvertible"]);
}

#[test]
fn losing_only_copyable_and_escapable_gives_a_finding_for_each() {
    let old = ["Swift.Copyable", "Swift.Escapable"];
    assert_eq!(removed(&old, &[]), ["Swift.Copyable", "Swift.Escapable"]);
}

/// `protocol P` of the module `Lib` that inherits from the `parents`, as DocC lists them.
fn protocol_inheriting(parents: &[&str]) -> Vec<String> {
    use crate::common::{lib_module, lib_page, tokens};
    let entries: String = parents
        .iter()
        .map(|p| format!("<li class='relationships-item'>{p}</li>"))
        .collect();
    let section = format!(
        "<section class='contenttable-section'><h3 class='contenttable-title'>Inherits From</h3>\
        <ul>{entries}</ul></section>"
    );
    let declaration = tokens(&[("keyword", "protocol"), ("text", " "), ("identifier", "P")]);
    let page = lib_page(&["P"], "Protocol", &format!("{declaration}{section}"));
    vec![lib_module(), page]
}

/// The parent each `PROTOCOL_SUPERTYPE_ADDED` finding names, and every other rule that fired.
fn gained(old: &[&str], new: &[&str]) -> (Vec<String>, Vec<&'static str>) {
    let found = crate::common::page_findings(&protocol_inheriting(old), &protocol_inheriting(new));
    let others = found
        .iter()
        .filter(|f| f.rule != "PROTOCOL_SUPERTYPE_ADDED")
        .map(|f| f.rule)
        .collect();
    let parents = found
        .into_iter()
        .filter(|f| f.rule == "PROTOCOL_SUPERTYPE_ADDED")
        .filter_map(|f| f.facts.after)
        .collect();
    (parents, others)
}

#[test]
fn a_protocol_that_gains_a_parent_protocol_gives_one_finding() {
    let (parents, others) = gained(&[], &["Swift.Sendable"]);
    assert_eq!(parents, ["Swift.Sendable"]);
    assert!(others.is_empty(), "{others:?}");
}

#[test]
fn a_protocol_that_gains_a_parent_next_to_one_it_had_gives_one_finding() {
    let (parents, _) = gained(
        &["Swift.Sendable"],
        &["Swift.Sendable", "Swift.Identifiable"],
    );
    assert_eq!(parents, ["Swift.Identifiable"]);
}

#[test]
fn a_parent_that_another_gained_parent_implies_is_not_reported_again() {
    let (parents, _) = gained(&[], &["Swift.Equatable", "Swift.Hashable"]);
    assert_eq!(parents, ["Swift.Hashable"]);
}

#[test]
fn a_protocol_that_keeps_its_parents_or_gains_only_inferred_ones_gives_no_finding() {
    assert!(
        gained(&["Swift.Sendable"], &["Swift.Sendable"])
            .0
            .is_empty()
    );
    assert!(
        gained(&[], &["Swift.Copyable", "Swift.Escapable"])
            .0
            .is_empty()
    );
    assert!(gained(&[], &["Swift.AnyObject"]).0.is_empty());
}

#[test]
fn a_protocol_that_loses_a_parent_still_gives_the_removal_finding() {
    let found = crate::common::page_findings(
        &protocol_inheriting(&["Swift.Sendable"]),
        &protocol_inheriting(&[]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "TYPE_SUPERTYPE_REMOVED");
}

#[test]
fn a_struct_that_gains_a_conformance_gives_no_finding() {
    let found = crate::common::page_findings(
        &struct_conforming_to(&[]),
        &struct_conforming_to(&["Swift.Sendable"]),
    );
    assert!(found.is_empty(), "{found:?}");
}
