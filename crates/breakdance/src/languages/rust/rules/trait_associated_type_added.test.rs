//! Unit tests for `trait_associated_type_added`, kept beside the code they check.

use super::*;

/// An associated type with no default, which every implementor must name, is required.
#[test]
fn an_associated_type_without_a_default_is_required() {
    assert!(is_required_type("type_alias", None));
}

/// An associated type with a default records a written type, so implementors need not name it.
#[test]
fn an_associated_type_with_a_default_is_not_required() {
    assert!(!is_required_type("type_alias", Some("u8")));
}

/// A member that is not an associated type is left to the other rules.
#[test]
fn a_method_is_not_an_associated_type() {
    assert!(!is_required_type("method", None));
}
