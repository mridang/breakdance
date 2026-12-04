//! Unit tests for `dialect`, kept beside the code they check.

use super::super::draft::Draft;
use super::*;
use crate::base::html::Page as Doc;

const CRATE: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>demo - Rust</title></head><body class="rustdoc mod crate">"#,
    r#"</body></html>"#
);
const FN: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>run in demo - Rust</title></head><body class="rustdoc fn"><pre "#,
    r#"class="rust item-decl"><code>pub fn run()</code></pre></body></html>"#
);

fn read(text: &str) -> Vec<Entry<RustSig>> {
    RustDialect.objects(&Doc::parse(text)).unwrap()
}

#[test]
fn a_page_that_is_not_rustdoc_has_no_objects() {
    assert!(read("<html><body class=\"x\"></body></html>").is_empty());
}

#[test]
fn an_item_page_is_one_entry_named_by_its_path() {
    let e = &read(FN)[0];
    assert_eq!(
        (e.kind, e.path.as_str(), e.name.as_str()),
        ("item", "demo::run", "run")
    );
}

#[test]
fn the_crate_root_is_marked_in_its_signature() {
    let e = read(CRATE).remove(0);
    assert!(e.sig.notes.crate_root);
}

#[test]
fn a_draft_finishes_into_the_symbol_it_stands_for() {
    let drafts = Draft::of_entry(read(FN).remove(0));
    assert_eq!(drafts.len(), 1);
    let symbol = drafts.into_iter().next().unwrap().finish();
    assert_eq!(symbol.id, "demo::run");
}
