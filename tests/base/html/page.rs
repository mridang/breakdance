//! Checks that Page::first_text collapses whitespace and reports a missing match as none.

use crate::common::PAGE;
use breakdance::base::html::Page;

#[test]
fn first_text_collapses_whitespace_and_is_none_without_a_match() {
    let page = Page::parse(PAGE);
    assert_eq!(
        page.first_text("title").unwrap().as_deref(),
        Some("one two")
    );
    assert_eq!(page.first_text("table").unwrap(), None);
}
