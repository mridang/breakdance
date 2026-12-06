//! Unit tests for `signature`, kept beside the private code they check. The expected values are
//! the scanner's behaviour before it moved to the shared base scanner, and must not change.

use super::Callable;
use crate::base::html::Brackets;

#[test]
fn split_top_commas_skips_commas_in_brackets_and_quotes() {
    assert_eq!(
        Brackets::default().split_top("a, b=1, *, c: int = 'x,y'", ','),
        vec!["a", " b=1", " *", " c: int = 'x,y'"]
    );
    assert_eq!(
        Brackets::default().split_top("f(a, [1, 2]), g", ','),
        vec!["f(a, [1, 2])", " g"]
    );
    assert_eq!(Brackets::default().split_top("a), b", ','), vec!["a), b"]);
}

#[test]
fn find_top_ignores_separators_inside_brackets() {
    let s = "x: dict[str, int] = {'a': 1}";
    assert_eq!(Brackets::default().find_top(s, ":"), Some(1));
    assert_eq!(
        Brackets::default().find_top(s, "="),
        Some(s.find(" = ").unwrap() + 1)
    );
    assert_eq!(Brackets::default().find_top("f(a=1)", "="), None);
}

#[test]
fn matching_close_follows_nested_brackets_and_quotes() {
    let nested = "pos(a, b=f(1)) -> str";
    assert_eq!(Brackets::default().matching_close(nested, 3), Some(13));
    let quoted = "f(')', x)";
    assert_eq!(Brackets::default().matching_close(quoted, 1), Some(8));
    let escaped = "g('it\\'s )', b)";
    assert_eq!(Brackets::default().matching_close(escaped, 1), Some(14));
    assert_eq!(Brackets::default().matching_close("f(a", 1), None);
}

#[test]
fn a_return_type_ends_at_the_colon_that_opens_a_definitions_body() {
    assert_eq!(
        Callable("a(x) -> int: ...").split().1,
        Some("int".to_string())
    );
    assert_eq!(
        Callable("a() -> dict[str, int]:\n    return {}").split().1,
        Some("dict[str, int]".to_string())
    );
    assert_eq!(Callable("a()").split().1, None);
}
