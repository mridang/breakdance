//! Unit tests for `convert`, kept beside the code they check.

use super::*;
use crate::base::html::Page as Doc;
use crate::languages::rust::page::objects;

const FN: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>run in demo - Rust</title></head><body class="rustdoc fn"><pre "#,
    r#"class="rust item-decl"><code>pub fn run()</code></pre></body></html>"#
);

#[test]
fn a_draft_finishes_into_the_symbol_it_stands_for() {
    let entry = objects(&Doc::parse(FN)).remove(0);
    let drafts = page_found(entry).members;
    assert_eq!(drafts.len(), 1);
    let symbol = finish(drafts.into_iter().next().unwrap());
    assert_eq!(symbol.id, "demo::run");
}
