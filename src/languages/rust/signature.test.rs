//! Unit tests for `signature`, kept beside the code they check.

use super::*;

#[test]
fn split_top_keeps_bracketed_commas_inside_their_piece() {
    assert_eq!(Text("A<B, C>, D").split_top(','), ["A<B, C>", "D"]);
}

#[test]
fn split_colon_takes_the_first_single_colon() {
    assert_eq!(
        Text("a: Vec<u8>").split_colon(),
        Some(("a".to_string(), "Vec<u8>".to_string()))
    );
}

#[test]
fn a_path_separator_is_not_a_colon() {
    assert_eq!(Text("std::fmt").split_colon(), None);
}

#[test]
fn ident_stops_at_the_first_non_identifier_character() {
    assert_eq!(Text("abc_1<T>").ident(), "abc_1");
}

#[test]
fn matching_skips_the_arrow_of_a_return_type() {
    assert_eq!(Text("<F: Fn() -> u8>").matching(0), Some(14));
}
