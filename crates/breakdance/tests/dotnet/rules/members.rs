//! Breaking-change rule tests for the .NET adapter.

use crate::common::builders::*;
use crate::common::rules::*;
use serde_json::json;

#[test]
fn adding_an_abstract_member_to_an_interface_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    let mut close = copy_of(&new, SEND);
    close.id = "Demo.Lib.ITransport#Close()".into();
    close.name = "Close".into();
    new.symbols.push(close);
    let finding = only_one(&of("INTERFACE_MEMBER_ADDED", &old, &new)).clone();
    assert_eq!(
        finding.message,
        "Method Demo.Lib.ITransport#Close() was added to a type that others implement or inherit"
    );
}

#[test]
fn adding_a_static_member_to_an_interface_is_not_breaking() {
    let old = fixture();
    let mut new = fixture();
    let mut close = copy_of(&new, SEND);
    close.id = "Demo.Lib.ITransport#Close()".into();
    close.name = "Close".into();
    close.modifiers = vec!["static".into()];
    new.symbols.push(close);
    assert!(of("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn removing_a_public_setter_is_breaking() {
    let old = with_property(fixture(), json!("public"));
    let new = with_property(fixture(), json!(null));
    let finding = only_one(&of("PROPERTY_SETTER_REMOVED", &old, &new)).clone();
    assert_eq!(
        finding.message,
        "Property Demo.Lib.Client#Name lost its setter"
    );
}

#[test]
fn a_private_setter_going_away_is_not_breaking() {
    let old = with_property(fixture(), json!("private"));
    let new = with_property(fixture(), json!(null));
    assert!(of("PROPERTY_SETTER_REMOVED", &old, &new).is_empty());
}
