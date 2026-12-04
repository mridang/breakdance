//! Unit tests for `doc`, kept beside the code they check.

use super::*;
use crate::base::html::Page;

/// The docstring text of the first `div` of an HTML fragment.
fn docstring(html: &str) -> Option<String> {
    let page = Page::parse(html);
    let div = Node(page.root()).first("div").expect("a div");
    Docstring::text(div)
}

/// Paragraphs are separated by a blank line, with their whitespace collapsed.
#[test]
fn paragraphs_are_separated_by_a_blank_line() {
    assert_eq!(
        docstring("<div><p>One\n  line.</p><p>Two <b>bold</b>.</p></div>").as_deref(),
        Some("One line.\n\nTwo bold.")
    );
}

/// A code block keeps its lines, and a line break reads as a space.
#[test]
fn code_keeps_its_lines_and_a_break_is_a_space() {
    assert_eq!(
        docstring("<div><p>a<br>b</p><pre>\n  x = 1\n  y\n\n</pre></div>").as_deref(),
        Some("a b\n\n  x = 1\n  y")
    );
}

/// Notes are left out of the text, and a docstring with no text has none.
#[test]
fn notes_are_left_out() {
    assert_eq!(
        docstring("<div><div class=\"note deprecated\">Gone</div></div>"),
        None
    );
}

/// The `:nodoc:` mark is dropped from the docs and makes the object internal.
#[test]
fn nodoc_is_dropped_and_marks_the_object_internal() {
    let doc = Doc::plain(Some("Hidden. :nodoc:"));
    assert_eq!(doc.clean().as_deref(), Some("Hidden."));
    assert!(doc.internal());
    assert!(!Doc::plain(Some("Shown.")).internal());
}

/// A bare deprecation is recorded only when it is flagged.
#[test]
fn a_flag_alone_records_a_bare_deprecation() {
    let doc = Doc::plain(None);
    assert_eq!(doc.deprecation(false), None);
    assert_eq!(
        doc.deprecation(true).map(|d| d.message),
        Some(None::<String>)
    );
}
