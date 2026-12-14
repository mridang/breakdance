//! The Ruby removal rule tests: inherited and moved members are not removals, and a removed class
//! is.

use super::fixtures::*;

#[test]
fn a_method_moved_to_the_superclass_is_not_a_removal() {
    let old = snapshot(vec![
        class("Client", None),
        method("Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![
        class("Base", None),
        method("Base", "hello", ModelVisibility::Public, vec![]),
        class("Client", Some("Base")),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_method_missing_from_every_ancestor_is_a_removal() {
    let old = snapshot(vec![
        class("Client", None),
        method("Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![class("Base", None), class("Client", Some("Base"))]);
    let found = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(messages(&found), ["public Method Client#hello was removed"]);
    assert_eq!(found[0].rule, "OBJECT_DECLARATION_REMOVED");
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::DeclarationRemoved);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "hello")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.package.as_deref(), Some("DemoLib"));
}

#[test]
fn a_removed_class_is_still_a_removal() {
    let old = snapshot(vec![class("Client", None)]);
    let new = snapshot(vec![]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_method_changing_scope_is_not_an_object_removal() {
    let old = snapshot(vec![method(
        "Client",
        "build",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![singleton("Client", "build")]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}
