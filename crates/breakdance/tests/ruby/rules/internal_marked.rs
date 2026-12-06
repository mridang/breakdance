//! The Ruby internal marker tests: a public symbol that gains the internal doc marker.

use super::fixtures::*;

#[test]
fn a_public_class_gaining_the_internal_marker_is_a_review_finding() {
    let old = snapshot(vec![class("Client", None)]);
    let mut marked = class("Client", None);
    marked.internal = true;
    let new = snapshot(vec![marked]);
    assert_eq!(
        messages(&run("INTERNAL_MARKED", &old, &new)),
        ["public Class Client is marked internal"]
    );
}

#[test]
fn a_symbol_already_marked_internal_is_not_a_finding() {
    let mut before = class("Client", None);
    before.internal = true;
    let mut after = class("Client", None);
    after.internal = true;
    let old = snapshot(vec![before]);
    let new = snapshot(vec![after]);
    assert!(run("INTERNAL_MARKED", &old, &new).is_empty());
}

#[test]
fn a_private_symbol_gaining_the_marker_is_not_a_finding() {
    let mut old_class = class("Client", None);
    old_class.visibility = ModelVisibility::Private;
    let mut marked = class("Client", None);
    marked.visibility = ModelVisibility::Private;
    marked.internal = true;
    let old = snapshot(vec![old_class]);
    let new = snapshot(vec![marked]);
    assert!(run("INTERNAL_MARKED", &old, &new).is_empty());
}
