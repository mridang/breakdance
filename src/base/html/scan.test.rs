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
    assert_eq!(
        Brackets::with_angles(&[]).split_top(s, ','),
        vec!["Dict<str, int>", " x"]
    );
}

#[test]
fn arrow_head_does_not_close_an_angle_when_arrows_are_on() {
    let s = "a<b -> c>, d";
    assert_eq!(
        Brackets::with_angles(&[]).split_top(s, ','),
        vec!["a<b -> c>, d"]
    );
    assert_eq!(
        Brackets::with_angles(&["->", "=>"]).split_top(s, ','),
        vec!["a<b -> c>", " d"]
    );
}

#[test]
fn fat_arrow_head_does_not_close_an_angle_when_arrows_are_on() {
    assert_eq!(
        Brackets::with_angles(&["->", "=>"]).split_top("a<b => c>, d", ','),
        vec!["a<b => c>", " d"]
    );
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

#[test]
fn backtick_quotes_hide_separators() {
    assert_eq!(
        Brackets::default().split_top("`a,b`, c", ','),
        vec!["`a,b`", " c"]
    );
}

#[test]
fn a_quote_of_another_kind_inside_a_literal_is_text() {
    assert_eq!(
        Brackets::default().split_top(r#""it's, here", x"#, ','),
        vec![r#""it's, here""#, " x"]
    );
}

#[test]
fn configured_pairs_replace_the_defaults() {
    let braces = Brackets {
        pairs: &[('{', '}')],
        quotes: &[],
        arrows: &[],
    };
    assert_eq!(
        braces.split_top("(a,b), {c,d}", ','),
        vec!["(a", "b)", " {c,d}"]
    );
}

#[test]
fn no_quotes_configured_means_quote_characters_are_text() {
    let plain = Brackets {
        pairs: &[],
        quotes: &[],
        arrows: &[],
    };
    assert_eq!(plain.split_top("'a,b'", ','), vec!["'a", "b'"]);
}

#[test]
fn unbalanced_closer_keeps_the_rest_as_one_part() {
    assert_eq!(Brackets::default().split_top("a), b", ','), vec!["a), b"]);
}

#[test]
fn split_of_empty_text_is_one_empty_part() {
    assert_eq!(Brackets::default().split_top("", ','), vec![""]);
}

#[test]
fn find_top_skips_matches_inside_brackets() {
    assert_eq!(Brackets::default().find_top("f(a=1) = 2", "="), Some(7));
    assert_eq!(Brackets::default().find_top("f(a=1)", "="), None);
}

#[test]
fn find_top_on_empty_text_is_none() {
    assert_eq!(Brackets::default().find_top("", ":"), None);
}

#[test]
fn matching_close_needs_an_unclosed_opener() {
    assert_eq!(Brackets::default().matching_close("f(a", 1), None);
    assert_eq!(Brackets::default().matching_close("", 0), None);
}

#[test]
fn top_starts_lists_only_top_level_characters() {
    assert_eq!(Brackets::default().top_starts("a(b)c"), vec![0, 1, 4]);
}

#[test]
fn only_the_listed_arrow_heads_close_nothing() {
    assert_eq!(
        Brackets::with_angles(&["=>"]).split_top("a<b => c>, d", ','),
        vec!["a<b => c>", " d"]
    );
    assert_eq!(
        Brackets::with_angles(&["->"]).split_top("a<b => c>, d", ','),
        vec!["a<b => c>, d"]
    );
}

#[test]
fn split_trimmed_drops_empty_parts_when_asked() {
    assert_eq!(
        Brackets::default().split_trimmed(" a , , b ,", ',', false),
        vec!["a", "b"]
    );
}

#[test]
fn split_trimmed_keeps_empty_parts_when_asked() {
    assert_eq!(
        Brackets::default().split_trimmed(" a ,, b ,", ',', true),
        vec!["a", "", "b", ""]
    );
}

#[test]
fn split_trimmed_of_nothing_is_one_part_only_when_kept() {
    assert_eq!(Brackets::default().split_trimmed("", ',', true), vec![""]);
    assert!(Brackets::default().split_trimmed("", ',', false).is_empty());
}
