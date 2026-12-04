//! Unit tests for `page`, kept beside the code they check.

use super::*;

/// The crate root page of `demo`.
const CRATE: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>demo - Rust</title></head><body class="rustdoc mod crate">"#,
    r#"</body></html>"#
);

/// The page of the function `demo::run`.
const FN: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>run in demo - Rust</title></head><body class="rustdoc fn"><pre "#,
    r#"class="rust item-decl"><code>pub fn run()</code></pre></body></html>"#
);

/// A page that rustdoc did not write reads as none.
#[test]
fn a_page_that_is_not_rustdoc_reads_as_none() {
    assert!(RustPage::read("<html><body class=\"x\"></body></html>").is_none());
}

/// An item page is named by its title and knows its kind.
#[test]
fn an_item_page_is_named_by_its_title() {
    let page = RustPage::read(FN).unwrap();
    assert_eq!((page.module.as_str(), page.name.as_str()), ("demo", "run"));
    assert_eq!(page.item().map(|(_, keyword)| keyword), Some("fn"));
    assert_eq!(page.decl("raw"), "pub fn run()");
    assert!(!page.is_root());
}

/// The crate root page is marked as the root.
#[test]
fn the_crate_root_is_marked() {
    let page = RustPage::read(CRATE).unwrap();
    assert!(page.is_root());
    assert_eq!(page.krate(), "demo");
}
