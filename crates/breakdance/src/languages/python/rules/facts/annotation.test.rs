//! Unit tests for `annotation`, kept beside the code they check.

use super::*;

#[test]
fn the_same_text_is_no_change() {
    assert!(Annotation::between("int", "int").is_none());
}

#[test]
fn an_optional_wrapper_widens_the_old_annotation() {
    let change = Annotation::between("int", "Optional[int]").unwrap();
    assert!(change.widens());
}

#[test]
fn a_union_with_none_widens_the_old_annotation() {
    let change = Annotation::between("int", "int | None").unwrap();
    assert!(change.widens());
}

#[test]
fn a_different_type_does_not_widen() {
    let change = Annotation::between("int", "str").unwrap();
    assert!(!change.widens());
}

#[test]
fn a_union_with_none_narrowing_to_its_type_narrows() {
    let change = Annotation::between("int | None", "int").unwrap();
    assert!(change.narrows());
    assert!(!change.widens());
}

#[test]
fn an_optional_wrapper_narrowing_to_its_type_narrows() {
    let change = Annotation::between("Optional[int]", "int").unwrap();
    assert!(change.narrows());
}

#[test]
fn widening_to_none_does_not_narrow() {
    let change = Annotation::between("int", "int | None").unwrap();
    assert!(!change.narrows());
}
