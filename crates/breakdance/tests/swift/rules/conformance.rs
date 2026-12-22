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
