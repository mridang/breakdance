//! The Ruby superclass rule tests: a public class whose superclass changes or is removed.

use super::fixtures::*;

#[test]
fn a_changed_superclass_is_a_finding() {
    let old = snapshot(vec![class("Client", Some("Base"))]);
    let new = snapshot(vec![class("Client", Some("Other"))]);
    let found = run("CLASS_SUPERCLASS_CHANGED", &old, &new);
    assert_eq!(
        messages(&found),
        [
            "The class Client changed its parent types from Base to Other. Code that uses the old parent fails."
        ]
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
    assert_eq!(
        found[0].message,
        "The class Client no longer extends or implements Base. Code that uses it that way fails."
    );
    assert_eq!(found[0].facts.code, Code::ParentRemoved);
    assert_eq!(found[0].facts.before.as_deref(), Some("Base"));
}

#[test]
fn gaining_a_superclass_or_an_object_superclass_is_not_a_finding() {
    let old = snapshot(vec![class("Client", Some("Object"))]);
    let new = snapshot(vec![class("Client", Some("Base"))]);
    assert!(run("CLASS_SUPERCLASS_CHANGED", &old, &new).is_empty());
    let plain = snapshot(vec![class("Client", None)]);
    assert!(run("CLASS_SUPERCLASS_CHANGED", &plain, &new).is_empty());
}

#[test]
fn a_superclass_narrowed_to_a_subclass_of_the_old_one_is_not_a_finding() {
    let old = snapshot(vec![class("ReportError", Some("StandardError"))]);
    let new = snapshot(vec![class("ReportError", Some("RuntimeError"))]);
    assert!(run("CLASS_SUPERCLASS_CHANGED", &old, &new).is_empty());
    let old = snapshot(vec![class("Client", Some("Base"))]);
    let new = snapshot(vec![
        class("Client", Some("Middle")),
        class("Middle", Some("Base")),
    ]);
    assert!(run("CLASS_SUPERCLASS_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_superclass_widened_or_replaced_by_an_unrelated_one_is_a_finding() {
    for (before, after) in [
        ("RuntimeError", "StandardError"),
        ("StandardError", "ScriptError"),
        ("ArgumentError", "RuntimeError"),
    ] {
        let old = snapshot(vec![class("ReportError", Some(before))]);
        let new = snapshot(vec![class("ReportError", Some(after))]);
        assert_eq!(run("CLASS_SUPERCLASS_CHANGED", &old, &new).len(), 1);
    }
}
