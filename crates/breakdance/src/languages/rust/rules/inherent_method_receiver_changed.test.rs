//! Unit tests for `inherent_method_receiver_changed`, kept beside the code they check.

use super::*;

/// A method whose parent is a type, not a trait, belongs to an inherent impl.
#[test]
fn a_method_of_a_type_is_inherent() {
    let traits = BTreeSet::from(["pkg::Shape".to_string()]);
    assert!(is_inherent(Some("pkg::Counter"), &traits));
}

/// A method declared by a trait is not inherent, so TRAIT_METHOD_RECEIVER_CHANGED reports it.
#[test]
fn a_method_of_a_trait_is_not_inherent() {
    let traits = BTreeSet::from(["pkg::Shape".to_string()]);
    assert!(!is_inherent(Some("pkg::Shape"), &traits));
}

/// A method without a parent has no type to belong to, so it is not inherent.
#[test]
fn a_method_without_a_parent_is_not_inherent() {
    assert!(!is_inherent(None, &BTreeSet::new()));
}
