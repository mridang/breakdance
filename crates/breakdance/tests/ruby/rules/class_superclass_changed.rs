//! The Ruby superclass rule tests: a public class whose superclass changes or is removed.

use super::fixtures::*;

#[test]
fn a_changed_superclass_is_a_finding() {
    let old = snapshot(vec![class("Client", Some("Base"))]);
    let new = snapshot(vec![class("Client", Some("Other"))]);
    let found = run("CLASS_SUPERCLASS_CHANGED", &old, &new);
    assert_eq!(
        messages(&found),
        ["public Class Client changed its superclass from Base to Other"]
    );
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParentChanged);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("class", "Client")
    );
    assert_eq!(fact.before.as_deref(), Some("Base"));
    assert_eq!(fact.after.as_deref(), Some("Other"));
}

#[test]
fn a_removed_superclass_is_a_finding() {
    let old = snapshot(vec![class("Client", Some("Base"))]);
    let new = snapshot(vec![class("Client", None)]);
    let found = run("CLASS_SUPERCLASS_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    assert!(found[0].message.ends_with("from Base to none"));
    assert_eq!(found[0].facts.code, Code::ParentChanged);
    assert_eq!(found[0].facts.after.as_deref(), Some("(none)"));
}

#[test]
fn gaining_a_superclass_or_an_object_superclass_is_not_a_finding() {
    let old = snapshot(vec![class("Client", Some("Object"))]);
    let new = snapshot(vec![class("Client", Some("Base"))]);
    assert!(run("CLASS_SUPERCLASS_CHANGED", &old, &new).is_empty());
    let plain = snapshot(vec![class("Client", None)]);
    assert!(run("CLASS_SUPERCLASS_CHANGED", &plain, &new).is_empty());
}
