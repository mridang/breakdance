//! Unit tests for `convert`, kept beside the code they check.

use crate::languages::rust::adapt_html;

/// The crate root page of `demo`.
const CRATE: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>demo - Rust</title></head><body class="rustdoc mod crate">"#,
    r#"<main><section id="main-content" class="content"></section></main>"#,
    r#"</body></html>"#
);

/// The page of a `#[non_exhaustive]` enum `demo::Kind`.
const KIND: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>Kind in demo - Rust</title></head><body class="rustdoc enum"><main>"#,
    r#"<section id="main-content" class="content"><pre class="rust item-decl"><code>"#,
    r#"<div class="code-attribute">#[non_exhaustive]</div>pub enum Kind {"#,
    "\n    A,\n}</code></pre></section></main></body></html>"
);

/// An attribute in the declaration becomes a modifier and an annotation.
#[test]
fn an_attribute_becomes_a_modifier_and_an_annotation() {
    let snapshot = adapt_html(&[CRATE, KIND]).unwrap();
    let kind = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "demo::Kind")
        .unwrap();
    assert!(kind.modifiers.iter().any(|m| m == "non_exhaustive"));
    assert!(kind.annotations.iter().any(|a| a == "non_exhaustive"));
}

/// Without a crate root page there is no snapshot.
#[test]
fn without_a_root_there_is_no_snapshot() {
    assert!(adapt_html(&[KIND]).is_err());
    assert!(adapt_html(&["<html></html>"]).is_err());
}
