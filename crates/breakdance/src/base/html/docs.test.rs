//! Unit tests for `docs`, kept beside the code they check.

use super::*;
use scraper::Html;

const DOCS: Docs = Docs {
    skip: &[".skip"],
    raw: &["pre"],
    blocks: &["p", "ul"],
};

/// Reads the markup as a docstring with the test rules.
fn read(html: &str) -> String {
    let doc = Html::parse_fragment(html);
    DOCS.read(Node(doc.root_element()))
}

#[test]
fn blocks_are_separated_by_a_blank_line() {
    assert_eq!(read("<p>one  two</p><p>three</p>"), "one two\n\nthree");
}

#[test]
fn inline_elements_keep_the_spaces_around_them() {
    assert_eq!(read("<p>see <code>x</code> here</p>"), "see x here");
}

#[test]
fn text_between_blocks_is_its_own_paragraph() {
    assert_eq!(read("<p>a</p>b<p>c</p>"), "a\n\nb\n\nc");
}

#[test]
fn skipped_elements_are_dropped_with_their_text() {
    assert_eq!(
        read("<p>a<span class=\"skip\">b</span>c</p><div class=\"skip\">gone</div>"),
        "ac"
    );
}

#[test]
fn raw_elements_keep_their_whitespace() {
    assert_eq!(read("<pre>a\n    b  c</pre>"), "a\n    b  c");
}

#[test]
fn blocks_inside_a_block_keep_their_own_paragraphs() {
    assert_eq!(read("<ul><p>x</p><p>y</p></ul>"), "x\n\ny");
}

#[test]
fn an_empty_docstring_reads_as_empty() {
    assert_eq!(read(""), "");
}

#[test]
fn whitespace_only_blocks_are_left_out() {
    assert_eq!(read("<p>   </p><p>kept</p>"), "kept");
}
