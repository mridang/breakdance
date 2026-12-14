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
