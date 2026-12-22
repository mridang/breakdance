//! Unit tests for `trait_method_receiver_changed`, kept beside the code they check.

use super::*;

/// The `self_receiver` attribute of a method with the given kind and text.
fn shaped(kind: &str, text: &str) -> String {
    serde_json::json!({ "kind": kind, "text": text }).to_string()
}

/// A method taking `&self` becoming one taking `&mut self` changes its receiver.
#[test]
fn a_ref_receiver_that_becomes_a_mut_ref_changes() {
    let old = shaped("ref", "&self");
    let new = shaped("ref_mut", "&mut self");
    assert_eq!(
        changed(Some(&old), Some(&new)),
        Some((
            Code::ParameterPassingChanged,
            "&self".to_string(),
            "&mut self".to_string()
        ))
    );
}

/// A method taking `self` becoming one taking `&self` changes its receiver.
#[test]
fn an_owned_receiver_that_becomes_a_ref_changes() {
    let old = shaped("value", "self");
    let new = shaped("ref", "&self");
    assert!(changed(Some(&old), Some(&new)).is_some());
}

/// The same receiver on both sides is not a change.
#[test]
fn the_same_receiver_is_not_changed() {
    let old = shaped("ref_mut", "&mut self");
    assert!(changed(Some(&old), Some(&old)).is_none());
}

/// Taking `mut self` for `self` keeps the kind, so it is not a change.
#[test]
fn a_mut_binding_on_an_owned_receiver_is_not_changed() {
    let old = shaped("value", "self");
    let new = shaped("value", "mut self");
    assert!(changed(Some(&old), Some(&new)).is_none());
}

/// A typed receiver spelled another way is a change.
#[test]
fn a_typed_receiver_spelled_another_way_changes() {
    let old = shaped("typed", "self: Box<Self>");
    let new = shaped("typed", "self: Rc<Self>");
    assert!(changed(Some(&old), Some(&new)).is_some());
}

/// A method without a receiver on either side has nothing to compare.
#[test]
fn a_method_without_a_receiver_is_not_compared() {
    let new = shaped("ref", "&self");
    assert!(changed(None, Some(&new)).is_none());
    assert!(changed(Some(&new), None).is_none());
}

/// A `&mut self` receiver that becomes `&self` is relaxed, and no other change of receiver is.
#[test]
fn a_mut_receiver_that_becomes_shared_is_relaxed_and_the_reverse_is_not() {
    let (shared, exclusive) = (shaped("ref", "&self"), shaped("ref_mut", "&mut self"));
    assert!(mut_relaxed(Some(&exclusive), Some(&shared)));
    assert!(!mut_relaxed(Some(&shared), Some(&exclusive)));
    assert!(!mut_relaxed(
        Some(&exclusive),
        Some(&shaped("value", "self"))
    ));
    assert!(!mut_relaxed(None, Some(&shared)));
}
