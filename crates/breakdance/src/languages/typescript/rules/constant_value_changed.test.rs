//! Unit tests for `constant_value_changed`, kept beside the code they check.

use super::*;

#[test]
fn a_value_typedoc_does_not_print_is_called_a_computed_value() {
    assert_eq!(readable("..."), "a computed value");
}

#[test]
fn a_printed_value_is_shown_as_it_is() {
    assert_eq!(readable("'FetchImpl'"), "'FetchImpl'");
}
