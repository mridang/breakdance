//! Unit tests for `struct_field_added`, kept beside the code they check.

use super::*;

/// A braced struct with every field public, and not `non_exhaustive`, has its literal named in
/// full, so a field added to it breaks literals.
#[test]
fn a_plain_struct_with_every_field_public_names_every_field() {
    assert!(literal_names_every_field(false, false, Some("plain")));
}

/// A `non_exhaustive` struct never has a literal that names every field.
#[test]
fn a_non_exhaustive_struct_is_not_constructible_by_literal() {
    assert!(!literal_names_every_field(true, false, Some("plain")));
}

/// A struct with private fields hidden from the page cannot be built by literal outside.
#[test]
fn a_struct_with_stripped_fields_is_not_constructible_by_literal() {
    assert!(!literal_names_every_field(false, true, Some("plain")));
}

/// Tuple and unit structs are left to their own rules, so they are not constructible here.
#[test]
fn a_tuple_or_unit_struct_is_not_constructible_by_literal() {
    assert!(!literal_names_every_field(false, false, Some("tuple")));
    assert!(!literal_names_every_field(false, false, Some("unit")));
    assert!(!literal_names_every_field(false, false, None));
}
