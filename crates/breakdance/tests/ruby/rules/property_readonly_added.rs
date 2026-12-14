//! The Ruby property rule tests: a property that loses its writer.

use super::fixtures::*;

#[test]
fn an_accessor_losing_its_writer_is_a_finding() {
    let old = snapshot(vec![property("Client", "name", false)]);
    let new = snapshot(vec![property("Client", "name", true)]);
    assert_eq!(
        messages(&run("PROPERTY_READONLY_ADDED", &old, &new)),
        ["The property name is now read-only. Code that writes to it fails."]
    );
    let found = run("PROPERTY_READONLY_ADDED", &old, &new);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ModifierAdded);
    assert_eq!(fact.modifier.as_deref(), Some("read-only"));
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("property", "name")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
}

#[test]
fn a_reader_gaining_a_writer_is_not_a_finding() {
    let old = snapshot(vec![property("Client", "name", true)]);
    let new = snapshot(vec![property("Client", "name", false)]);
    assert!(run("PROPERTY_READONLY_ADDED", &old, &new).is_empty());
}

#[test]
fn a_property_becoming_read_only_while_private_is_not_a_finding() {
    let mut old = property("Client", "name", false);
    old.visibility = ModelVisibility::Private;
    let mut new = property("Client", "name", true);
    new.visibility = ModelVisibility::Private;
    assert!(
        run(
            "PROPERTY_READONLY_ADDED",
            &snapshot(vec![old]),
            &snapshot(vec![new])
        )
        .is_empty()
    );
}
