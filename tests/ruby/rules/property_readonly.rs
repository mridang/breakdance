//! The Ruby property rule tests: a property that loses its writer.

use super::fixtures::*;

#[test]
fn an_accessor_losing_its_writer_is_a_finding() {
    let old = snapshot(vec![property("Client", "name", false)]);
    let new = snapshot(vec![property("Client", "name", true)]);
    assert_eq!(
        messages(&run("PROPERTY_BECAME_READONLY", &old, &new)),
        ["public Property Client#name became read-only"]
    );
}

#[test]
fn a_reader_gaining_a_writer_is_not_a_finding() {
    let old = snapshot(vec![property("Client", "name", true)]);
    let new = snapshot(vec![property("Client", "name", false)]);
    assert!(run("PROPERTY_BECAME_READONLY", &old, &new).is_empty());
}
