//! Unit tests for `symbol_page`, kept beside the private code they check.

use super::*;
use crate::base::html::Page;

/// A symbol page: a structure `S` in the module `M`, with a canonical URL.
const PAGE: &str = "<html><head><meta property='og:url' content='https://x/documentation/m/s'>\
    </head><body><main><div class='topictitle'><span class='eyebrow'>Structure</span>\
    <h1 class='title'>S</h1></div><div class='hierarchy-item'><a class='parent'>M</a></div>\
    </main></body></html>";

#[test]
/// A symbol page reads as one page with its kind and its dotted path.
fn a_symbol_page_reads_as_one_page() {
    let page = Page::parse(PAGE);
    let read = read_page(Node(page.root())).expect("a symbol page");
    assert_eq!(read.kind, "swift.struct");
    assert_eq!(read.path.dotted(), "M.S");
}

#[test]
/// A page that documents neither a symbol nor a module reads as nothing.
fn a_page_without_a_symbol_reads_as_nothing() {
    let page = Page::parse("<p>x</p>");
    assert!(read_page(Node(page.root())).is_none());
}

#[test]
/// A platform entry reads its domain and its major and minor version.
fn a_platform_reads_its_domain_and_version() {
    let read = platform("macOS 12.5+").expect("a platform");
    assert_eq!(read.domain, "macOS");
    assert_eq!(read.introduced.map(|v| (v.major, v.minor)), Some((12, 5)));
}

#[test]
/// A platform entry without a numeric version is skipped.
fn a_platform_without_a_numeric_version_is_skipped() {
    assert!(platform("macOS").is_none());
    assert!(platform("macOS beta").is_none());
}
