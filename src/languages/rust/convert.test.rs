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

/// The page of a struct `demo::Point` whose heading links its source.
const POINT: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>Point in demo - Rust</title></head><body class="rustdoc struct"><main>"#,
    r#"<section id="main-content" class="content"><div class="main-heading">"#,
    r#"<span class="sub-heading"><a class="src" href="../src/demo/lib.rs.html#7-9">Source</a>"#,
    r#"</span></div><pre class="rust item-decl"><code>pub struct Point {"#,
    r#" pub x: i32 }</code></pre><span id="structfield.x" class="structfield">"#,
    r#"<code>x: i32</code></span></section></main></body></html>"#
);

/// An item is located by its heading's source link, and its field inherits the item's file.
#[test]
fn a_field_inherits_the_file_of_its_item() {
    let snapshot = adapt_html(&[CRATE, POINT]).unwrap();
    let find = |id: &str| snapshot.symbols.iter().find(|s| s.id == id).unwrap();
    let point = find("demo::Point");
    let at = point.location.clone().unwrap();
    assert_eq!((at.file.as_str(), at.line), ("src/lib.rs", Some(7)));
    assert!(!point.ext.contains_key("location.derived"));
    let x = find("demo::Point.x");
    let at = x.location.clone().unwrap();
    assert_eq!((at.file.as_str(), at.line), ("src/lib.rs", None));
    assert_eq!(x.ext.get("location.derived"), Some(&true.into()));
}
