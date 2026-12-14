//! Visibility rules: an open member that loses `open`, or leaves the public API.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Visibility;

const FETCH: &str = "DemoLib.Client.fetch()";

#[test]
fn an_open_method_becoming_public_gives_one_finding() {
    let old = with_modifiers(base(), FETCH, &["open"]);
    let new = base();
    let findings = run("OBJECT_VISIBILITY_NARROWED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The method fetch changed from open to public. Some outside code can no longer use it as before."
    );
}

#[test]
fn an_open_method_becoming_internal_is_a_removal_not_a_narrowing() {
    let old = with_modifiers(base(), FETCH, &["open"]);
    let mut new = base();
    sym(&mut new, FETCH).visibility = Visibility::Internal;
    assert!(run("OBJECT_VISIBILITY_NARROWED", &old, &new).is_empty());
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn an_open_method_that_becomes_public_gives_the_open_and_public_words() {
    let old = with_modifiers(base(), FETCH, &["open"]);
    let finding = only(run("OBJECT_VISIBILITY_NARROWED", &old, &base()));
    assert_eq!(finding.facts.code, Code::AccessReduced);
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "fetch");
    assert_eq!(finding.facts.before.as_deref(), Some("open"));
    assert_eq!(finding.facts.after.as_deref(), Some("public"));
}

#[test]
fn a_removed_public_method_gives_its_kind_and_name() {
    let mut new = base();
    new.symbols.retain(|s| s.id != FETCH);
    let finding = only(run("OBJECT_DECLARATION_REMOVED", &base(), &new));
    assert_eq!(finding.facts.code, Code::DeclarationRemoved);
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "fetch");
}
