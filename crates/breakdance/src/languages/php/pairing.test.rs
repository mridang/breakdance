//! Unit tests for `pairing`, kept beside the code they check.

use super::*;

#[test]
fn a_class_or_function_name_is_lowercase_in_its_key() {
    assert_eq!(pairing_key("Ns\\Cls"), "ns\\cls");
    assert_eq!(pairing_key("Ns\\fn()"), "ns\\fn()");
}

#[test]
fn a_method_name_is_lowercase_in_its_key_with_its_class() {
    assert_eq!(
        pairing_key("Ns\\Cls::casingChanged()"),
        "ns\\cls::casingchanged()"
    );
}

#[test]
fn a_property_and_a_constant_keep_their_case() {
    assert_eq!(pairing_key("Ns\\Cls::$Prop"), "ns\\cls::$Prop");
    assert_eq!(pairing_key("Ns\\Cls::MAX"), "ns\\cls::MAX");
}
