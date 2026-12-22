//! Unit tests for how a Dart type change is graded, kept beside the code they check.

use super::*;
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::side::Side;
use std::collections::HashMap;

/// A change between two empty snapshots: the grading only needs the builtin names they know.
fn hierarchy() -> Hierarchy {
    let empty = || Side::new(Vec::new(), Default::default(), HashMap::new());
    Hierarchy::of(&Change::of(empty(), empty()))
}

/// Whether a read of `old` as `new` breaks.
fn breaks_readers(old: &str, new: &str) -> bool {
    let hierarchy = hierarchy();
    TypeChange::new(old, new, &hierarchy).breaks_readers()
}

#[test]
fn a_dynamic_read_as_a_static_type_breaks() {
    assert!(breaks_readers("dynamic", "Object?"));
    assert!(breaks_readers("dynamic", "int"));
}

#[test]
fn a_dynamic_read_as_dynamic_does_not_break() {
    assert!(!breaks_readers("dynamic", "dynamic"));
}

#[test]
fn a_narrowed_read_does_not_break() {
    assert!(!breaks_readers("num", "int"));
}

#[test]
fn a_widened_argument_does_not_break() {
    let hierarchy = hierarchy();
    assert!(!TypeChange::new("String", "String?", &hierarchy).breaks_argument());
}

#[test]
fn a_generic_return_widened_in_its_argument_breaks() {
    assert!(breaks_readers("Future<int>", "Future<Object>"));
}

#[test]
fn a_generic_return_narrowed_in_its_argument_does_not_break() {
    assert!(!breaks_readers("Future<Object>", "Future<int>"));
}

#[test]
fn a_generic_argument_widened_to_a_supertype_does_not_break() {
    let hierarchy = hierarchy();
    assert!(!TypeChange::new("List<int>", "List<num>", &hierarchy).breaks_argument());
    assert!(TypeChange::new("List<num>", "List<int>", &hierarchy).breaks_argument());
}

#[test]
fn parameter_names_of_a_function_type_are_not_part_of_it() {
    let bare = TypeText::without_parameter_names;
    assert_eq!(bare("void Function(int a)"), bare("void Function(int b)"));
    assert_eq!(bare("void Function(int a)"), "void Function(int)");
    assert_eq!(
        bare("int Function(String a, {required int b, List<int>? c})"),
        "int Function(String, {required int, List<int>?})"
    );
    assert_ne!(
        bare("void Function(int a)"),
        bare("void Function(String a)")
    );
    assert_eq!(bare("List<int>"), "List<int>");
}

#[test]
fn a_renamed_type_parameter_is_followed_through_a_written_type() {
    let renames = [("T".to_string(), "E".to_string())];
    assert_eq!(TypeText::renamed("T?", &renames), "E?");
    assert_eq!(TypeText::renamed("Map<T, Tag>", &renames), "Map<E, Tag>");
}
