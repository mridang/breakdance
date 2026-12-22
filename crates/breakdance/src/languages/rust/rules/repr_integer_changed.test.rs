//! Unit tests for `repr_integer_changed`, kept beside the code they check.

use super::*;

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn the_integer_type_is_the_integer_among_the_repr_words() {
    assert_eq!(
        ReprIntegerChanged::integer(&names(&["C", "u16"])),
        Some("u16")
    );
}

#[test]
fn a_repr_without_an_integer_has_no_integer_type() {
    assert_eq!(
        ReprIntegerChanged::integer(&names(&["C", "align(4)"])),
        None
    );
}
