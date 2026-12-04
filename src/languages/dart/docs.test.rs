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

#[test]
fn comment_markers_are_stripped() {
    assert_eq!(strip_markers("/// one\n/// two"), Some("one\ntwo".into()));
}

#[test]
fn a_block_comment_loses_its_stars() {
    assert_eq!(strip_markers("/** one */"), Some("one".into()));
}

#[test]
fn an_empty_docstring_is_none() {
    assert_eq!(strip_markers("///"), None);
}
