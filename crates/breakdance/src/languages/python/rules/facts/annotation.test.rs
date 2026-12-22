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

#[test]
fn a_list_widened_to_a_sequence_with_the_same_arguments_widens_as_a_collection() {
    for (from, to) in [
        ("List[int]", "Sequence[int]"),
        ("list[int]", "Sequence[int]"),
        ("typing.List[int]", "typing.Sequence[int]"),
        ("List[int]", "Iterable[int]"),
        ("Dict[str, int]", "Mapping[str, int]"),
        ("Set[str]", "collections.abc.Set[str]"),
        ("Sequence[int]", "Collection[int]"),
        ("List[int] | None", "Sequence[int] | None"),
    ] {
        let change = Annotation::between(from, to).unwrap();
        assert!(change.widens_collection(), "{from} -> {to}");
        assert!(!change.narrows_collection(), "{from} -> {to}");
    }
}

#[test]
fn a_sequence_narrowed_to_a_list_narrows_as_a_collection_and_does_not_widen() {
    let change = Annotation::between("Sequence[int]", "List[int]").unwrap();
    assert!(change.narrows_collection());
    assert!(!change.widens_collection());
}

#[test]
fn a_collection_with_other_arguments_or_an_unrelated_type_is_not_widened() {
    for (from, to) in [
        ("List[int]", "Sequence[str]"),
        ("List[int]", "Sequence"),
        ("List[int]", "Mapping[int, int]"),
        ("Set[int]", "Sequence[int]"),
        ("Sequence[int]", "Set[int]"),
        ("Dict[str, int]", "Sequence[str]"),
    ] {
        let change = Annotation::between(from, to).unwrap();
        assert!(!change.widens_collection(), "{from} -> {to}");
        assert!(!change.narrows_collection(), "{from} -> {to}");
    }
}

#[test]
fn any_narrowing_to_a_concrete_type_narrows_from_any() {
    for from in ["Any", "typing.Any", "object"] {
        let change = Annotation::between(from, "int").unwrap();
        assert!(change.narrows_from_any(), "{from}");
    }
}

#[test]
fn a_concrete_type_widening_to_any_does_not_narrow_from_any() {
    assert!(
        !Annotation::between("int", "Any")
            .unwrap()
            .narrows_from_any()
    );
    assert!(
        !Annotation::between("int", "str")
            .unwrap()
            .narrows_from_any()
    );
    assert!(
        !Annotation::between("Any", "object")
            .unwrap()
            .narrows_from_any()
    );
}

#[test]
fn two_spellings_of_one_standard_collection_are_no_change() {
    assert!(Annotation::between("List[int]", "list[int]").is_none());
    assert!(Annotation::between("typing.Dict[str, int]", "dict[str,int]").is_none());
    assert!(Annotation::between("Set[str]", "set[str]").is_none());
}

#[test]
fn two_spellings_of_one_optional_are_no_change() {
    assert!(Annotation::between("Optional[int]", "int | None").is_none());
    assert!(Annotation::between("typing.Optional[int]", "None | int").is_none());
    assert!(Annotation::between("Optional[int]", "Union[int, None]").is_none());
}

#[test]
fn two_spellings_inside_a_type_argument_are_no_change() {
    assert!(Annotation::between("List[Optional[int]]", "list[int | None]").is_none());
    assert!(
        Annotation::between("Callable[[List[int]], str]", "Callable[[list[int]], str]").is_none()
    );
}

#[test]
fn a_different_element_type_is_still_a_change() {
    assert!(Annotation::between("List[int]", "list[str]").is_some());
    assert!(Annotation::between("List[int]", "list[int | None]").is_some());
    assert!(Annotation::between("Callable[[int], str]", "Callable[[str], str]").is_some());
}

#[test]
fn an_optional_that_loses_or_changes_its_type_is_still_a_change() {
    assert!(Annotation::between("Optional[int]", "int").is_some());
    assert!(Annotation::between("Optional[int]", "Optional[str]").is_some());
    assert!(Annotation::between("Optional[int]", "str | None").is_some());
}
