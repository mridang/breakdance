//! The Ruby method-now-abstract tests: a method that starts to raise NotImplementedError.

use super::fixtures::*;
use breakdance::model::TypeRef;

/// The method with `error` added to its raised exceptions.
fn raising(mut s: Symbol, error: &str) -> Symbol {
    s.signature
        .as_mut()
        .unwrap()
        .throws
        .push(TypeRef::text(error));
    s
}

#[test]
fn a_public_method_that_starts_to_raise_not_implemented_error_is_a_finding() {
    let old = snapshot(vec![method(
        "Tally",
        "doubled",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![raising(
        method("Tally", "doubled", ModelVisibility::Public, vec![]),
        "NotImplementedError",
    )]);
    let found = run("METHOD_NOW_ABSTRACT", &old, &new);
    assert_eq!(found.len(), 1);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ModifierAdded);
    assert_eq!(fact.modifier.as_deref(), Some("abstract"));
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "doubled")
    );
    assert_eq!(fact.owner.as_deref(), Some("Tally"));
}

#[test]
fn a_method_that_already_raised_not_implemented_error_is_not_a_finding() {
    let old = snapshot(vec![raising(
        method("Tally", "doubled", ModelVisibility::Public, vec![]),
        "NotImplementedError",
    )]);
    let new = snapshot(vec![raising(
        method("Tally", "doubled", ModelVisibility::Public, vec![]),
        "NotImplementedError",
    )]);
    assert!(run("METHOD_NOW_ABSTRACT", &old, &new).is_empty());
}

#[test]
fn a_private_method_that_starts_to_raise_not_implemented_error_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Tally",
        "doubled",
        ModelVisibility::Private,
        vec![],
    )]);
    let new = snapshot(vec![raising(
        method("Tally", "doubled", ModelVisibility::Private, vec![]),
        "NotImplementedError",
    )]);
    assert!(run("METHOD_NOW_ABSTRACT", &old, &new).is_empty());
}
