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

#[test]
fn a_union_that_keeps_the_old_type_widens_as_a_union() {
    let change = Annotation::between("str", "Union[str, bytes]").unwrap();
    assert!(change.widens_union());
    assert!(!change.widens());
}

#[test]
fn a_pipe_union_that_keeps_the_old_type_widens_as_a_union() {
    let change = Annotation::between("str", "str | bytes").unwrap();
    assert!(change.widens_union());
}

#[test]
fn a_union_that_keeps_every_old_member_widens_as_a_union() {
    let change = Annotation::between("Union[int, str]", "Union[int, str, bytes]").unwrap();
    assert!(change.widens_union());
}

#[test]
fn a_union_that_drops_an_old_member_does_not_widen_as_a_union() {
    let change = Annotation::between("Union[str, bytes]", "str").unwrap();
    assert!(!change.widens_union());
}

#[test]
fn a_different_type_does_not_widen_as_a_union() {
    let change = Annotation::between("int", "Union[str, bytes]").unwrap();
    assert!(!change.widens_union());
}

#[test]
fn a_member_with_brackets_keeps_its_comma_inside_the_member() {
    let change = Annotation::between("dict[str, int]", "Union[dict[str, int], None]").unwrap();
    assert!(change.widens_union());
}

#[test]
fn a_union_narrowing_to_one_of_its_members_narrows() {
    let change = Annotation::between("Union[int, str]", "int").unwrap();
    assert!(change.narrows());
}

#[test]
fn a_pipe_union_narrowing_to_some_of_its_members_narrows() {
    let change = Annotation::between("int | str | bytes", "int | str").unwrap();
    assert!(change.narrows());
}

#[test]
fn a_union_changing_to_a_foreign_type_does_not_narrow() {
    let change = Annotation::between("Union[int, str]", "bytes").unwrap();
    assert!(!change.narrows());
}

#[test]
fn a_type_widening_to_a_union_does_not_narrow() {
    let change = Annotation::between("int", "Union[int, str]").unwrap();
    assert!(!change.narrows());
}

#[test]
fn any_accepts_every_value_the_old_annotation_did() {
    for any in ["Any", "typing.Any", "typing_extensions.Any", "object"] {
        assert!(
            Annotation::between("int", any).unwrap().widens_to_any(),
            "{any}"
        );
    }
}

#[test]
fn a_different_type_is_not_any() {
    assert!(!Annotation::between("Any", "int").unwrap().widens_to_any());
    assert!(!Annotation::between("int", "str").unwrap().widens_to_any());
}
