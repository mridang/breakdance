//! The Ruby mixin rule tests: a public class or module that stops including or extending a module.

use super::fixtures::*;

#[test]
fn an_included_module_that_is_no_longer_included_is_a_finding() {
    let old = snapshot(vec![related(class("Client", None), "includes", "Util")]);
    let new = snapshot(vec![class("Client", None)]);
    let found = run("MIXIN_REMOVED", &old, &new);
    assert_eq!(
        messages(&found),
        [
            "The class Client no longer extends or implements Util. Code that uses it that way fails."
        ]
    );
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParentRemoved);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("class", "Client")
    );
    assert_eq!(fact.before.as_deref(), Some("Util"));
}

#[test]
fn an_extended_module_that_is_no_longer_extended_is_a_finding() {
    let old = snapshot(vec![related(class("Client", None), "extends", "Helpers")]);
    let new = snapshot(vec![class("Client", None)]);
    let found = run("MIXIN_REMOVED", &old, &new);
    assert_eq!(
        messages(&found),
        [
            "The class Client no longer extends or implements Helpers. Code that uses it that way fails."
        ]
    );
    assert_eq!(found[0].facts.code, Code::ParentRemoved);
    assert_eq!(found[0].facts.before.as_deref(), Some("Helpers"));
}

#[test]
fn a_module_included_through_the_superclass_is_not_a_finding() {
    let old = snapshot(vec![
        related(class("Client", Some("Base")), "includes", "Util"),
        class("Base", None),
    ]);
    let new = snapshot(vec![
        class("Client", Some("Base")),
        related(class("Base", None), "includes", "Util"),
    ]);
    assert!(run("MIXIN_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_module_that_is_still_listed_is_not_a_finding() {
    let old = snapshot(vec![related(class("Client", None), "includes", "Util")]);
    let new = snapshot(vec![related(class("Client", None), "includes", "Util")]);
    assert!(run("MIXIN_REMOVED", &old, &new).is_empty());
}

#[test]
fn an_include_that_becomes_an_extend_is_a_finding() {
    let old = snapshot(vec![related(class("Client", None), "includes", "Util")]);
    let new = snapshot(vec![related(class("Client", None), "extends", "Util")]);
    let found = run("MIXIN_REMOVED", &old, &new);
    assert_eq!(
        messages(&found),
        [
            "The class Client no longer extends or implements Util. Code that uses it that way fails."
        ]
    );
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParentRemoved);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("class", "Client")
    );
    assert_eq!(fact.before.as_deref(), Some("Util"));
}

#[test]
fn the_superclass_recorded_as_extends_is_not_a_mixin() {
    let old = snapshot(vec![related(
        class("Client", Some("Base")),
        "extends",
        "Base",
    )]);
    let new = snapshot(vec![class("Client", None)]);
    assert!(run("MIXIN_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_private_class_losing_a_mixin_is_not_a_finding() {
    let mut old_class = class("Client", None);
    old_class.visibility = ModelVisibility::Private;
    let old = snapshot(vec![related(old_class, "includes", "Util")]);
    let new = snapshot(vec![class("Client", None)]);
    assert!(run("MIXIN_REMOVED", &old, &new).is_empty());
}
