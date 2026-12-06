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
