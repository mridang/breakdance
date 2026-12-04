//! Unit tests for `dialect`, kept beside the private code they check.

use super::*;

const PAGE: &str = "<html><head><meta property='og:url' content='https://x/documentation/m/s'>\
    </head><body><main><div class='topictitle'><span class='eyebrow'>Structure</span>\
    <h1 class='title'>S</h1></div><div class='hierarchy-item'><a class='parent'>M</a></div>\
    </main></body></html>";

#[test]
fn a_symbol_page_reads_as_one_entry() {
    let objects = SwiftDialect.objects(&Page::parse(PAGE)).unwrap();
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].kind, "swift.struct");
    assert_eq!(objects[0].path, "M/S");
}

#[test]
fn a_page_without_a_symbol_reads_as_nothing() {
    let objects = SwiftDialect.objects(&Page::parse("<p>x</p>")).unwrap();
    assert!(objects.is_empty());
}
