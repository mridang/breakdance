//! Unit tests for `impl_associated_type_changed`, kept beside the code they check.

use super::*;
use serde_json::json;

/// An impl entry of `trait_name` that gives the associated type `item` the type `ty`.
fn entry(trait_name: &str, item: &str, ty: &str) -> Value {
    json!({"trait": trait_name, "assoc_types": {item: ty}})
}

/// An associated type that an impl gives a different type is reported with both types.
#[test]
fn an_associated_type_given_another_type_is_changed() {
    let old = vec![entry("Shape", "Unit", "f64")];
    let new = vec![entry("Shape", "Unit", "f32")];
    assert_eq!(
        changed_types(&old, &new),
        [(
            "Shape::Unit".to_string(),
            "f64".to_string(),
            "f32".to_string()
        )]
    );
}

/// An associated type given the same type on both sides is not changed.
#[test]
fn an_associated_type_given_the_same_type_is_not_changed() {
    let old = vec![entry("Shape", "Unit", "f64")];
    assert!(changed_types(&old, &old).is_empty());
}

/// An impl that did not write the associated type in the new version is not compared.
#[test]
fn an_associated_type_the_new_impl_does_not_write_is_not_compared() {
    let old = vec![entry("Shape", "Unit", "f64")];
    let new = vec![json!({"trait": "Shape", "assoc_types": {}})];
    assert!(changed_types(&old, &new).is_empty());
}

/// An impl of a different trait is not compared with this one.
#[test]
fn an_impl_of_another_trait_is_not_compared() {
    let old = vec![entry("Shape", "Unit", "f64")];
    let new = vec![entry("Other", "Unit", "f32")];
    assert!(changed_types(&old, &new).is_empty());
}
