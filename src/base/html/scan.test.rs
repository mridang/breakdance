//! Unit tests for `scan`, kept beside the private code they check.

use super::*;

#[test]
fn default_brackets_count_round_square_and_curly_only() {
    let s = "Dict<str, int>, x";
    assert_eq!(
        Brackets::default().split_top(s, ','),
        vec!["Dict<str", " int>", " x"]
    );
}

#[test]
fn angle_brackets_nest_when_enabled() {
    let s = "Dict<str, int>, x";
    let angles = Brackets {
        angles: true,
        arrows: false,
    };
    assert_eq!(angles.split_top(s, ','), vec!["Dict<str, int>", " x"]);
}

#[test]
fn arrow_head_does_not_close_an_angle_when_arrows_are_on() {
    let s = "a<b -> c>, d";
    let angles = Brackets {
        angles: true,
        arrows: false,
    };
    let arrows = Brackets {
        angles: true,
        arrows: true,
    };
    assert_eq!(angles.split_top(s, ','), vec!["a<b -> c>, d"]);
    assert_eq!(arrows.split_top(s, ','), vec!["a<b -> c>", " d"]);
}

#[test]
fn quotes_hide_brackets_and_escaped_quotes_do_not_end_a_literal() {
    let s = r"f('a)b', 'it\'s ]'), g";
    assert_eq!(
        Brackets::default().split_top(s, ','),
        vec![r"f('a)b', 'it\'s ]')", " g"]
    );
    assert_eq!(Brackets::default().matching_close(s, 1), Some(18));
}
