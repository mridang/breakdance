//! The Ruby kind rule tests: a class that becomes a module, and back.

use super::fixtures::*;

#[test]
fn a_class_becoming_a_module_is_a_finding() {
    let old = snapshot(vec![class("Client", None)]);
    let new = snapshot(vec![module("Client")]);
    let found = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_eq!(
        messages(&found),
        ["Client changed kind from Class to Mixin. Code that relies on the old kind fails."]
    );
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::DeclarationKindChanged);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("class", "Client")
    );
    assert_eq!(fact.before.as_deref(), Some("Class"));
    assert_eq!(fact.after.as_deref(), Some("Mixin"));
}

#[test]
fn a_module_becoming_a_class_is_a_finding() {
    let old = snapshot(vec![module("Client")]);
    let new = snapshot(vec![class("Client", None)]);
    assert_eq!(run("OBJECT_KIND_CHANGED", &old, &new).len(), 1);
}
