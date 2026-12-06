//! Unit tests for `tuple_struct_field_added`, kept beside the code they check.

use super::*;

/// A plain tuple struct with every field public is one a constructor call names in full.
#[test]
fn a_plain_tuple_struct_names_every_field() {
    assert!(names_every_field(false, false, Some("tuple")));
}

/// A `non_exhaustive` tuple struct is never named in full by a caller.
#[test]
fn a_non_exhaustive_tuple_struct_does_not_name_every_field() {
    assert!(!names_every_field(true, false, Some("tuple")));
}

/// A tuple struct with a private field hidden from the page does not name every field.
#[test]
fn a_tuple_struct_with_hidden_fields_does_not_name_every_field() {
    assert!(!names_every_field(false, true, Some("tuple")));
}

/// A braced struct is STRUCT_FIELD_ADDED's case, not this one.
#[test]
fn a_braced_struct_is_not_a_tuple_struct() {
    assert!(!names_every_field(false, false, Some("plain")));
}

/// A unit struct has no fields to add to.
#[test]
fn a_unit_struct_is_not_a_tuple_struct() {
    assert!(!names_every_field(false, false, Some("unit")));
}
