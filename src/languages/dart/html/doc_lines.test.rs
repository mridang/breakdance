use super::*;

#[test]
fn each_line_is_a_doc_comment_line() {
    assert_eq!(
        DocLines::new("one\n\ntwo").render(),
        "/// one\n///\n/// two"
    );
}

#[test]
fn trailing_spaces_are_dropped() {
    assert_eq!(DocLines::new("  x  ").render(), "///   x");
}
