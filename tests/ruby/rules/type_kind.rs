//! The Ruby kind rule tests: a class that becomes a module, and back.

use super::fixtures::*;

#[test]
fn a_class_becoming_a_module_is_a_finding() {
    let old = snapshot(vec![class("Client", None)]);
    let new = snapshot(vec![module("Client")]);
    let found = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_eq!(messages(&found), ["public Class Client became a Mixin"]);
}

#[test]
fn a_module_becoming_a_class_is_a_finding() {
    let old = snapshot(vec![module("Client")]);
    let new = snapshot(vec![class("Client", None)]);
    assert_eq!(run("OBJECT_KIND_CHANGED", &old, &new).len(), 1);
}
