//! The finality rules: a public class or member gains `final`, so it can no longer be subclassed or
//! overridden.

use super::snapshots::*;
use breakdance::ir::taxonomy::{Code, Impact};
use breakdance::model::Kind;

const CLIENT: &str = "DemoLib.Client";
const FETCH: &str = "DemoLib.Client.fetch()";

#[test]
fn an_open_class_that_becomes_final_gives_one_finding_with_the_final_modifier() {
    let mut old = with_modifiers(base(), CLIENT, &["open"]);
    sym(&mut old, CLIENT).kind = Kind::Class;
    let mut new = with_modifiers(base(), CLIENT, &["final"]);
    sym(&mut new, CLIENT).kind = Kind::Class;
    let finding = only(run("CLASS_FINAL_ADDED", &old, &new));
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("final"));
    assert_eq!(finding.facts.impact, Impact::Implementers);
    assert_eq!(finding.facts.kind, "class");
    assert_eq!(finding.facts.name, "Client");
}

#[test]
fn an_open_method_that_becomes_final_gives_one_finding_with_its_owner() {
    let old = with_modifiers(base(), FETCH, &["open"]);
    let new = with_modifiers(base(), FETCH, &["final"]);
    let finding = only(run("MEMBER_FINAL_ADDED", &old, &new));
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("final"));
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "fetch");
    assert_eq!(finding.facts.owner.as_deref(), Some("DemoLib.Client"));
}
