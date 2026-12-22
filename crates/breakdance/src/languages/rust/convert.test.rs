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

/// The page of a function `demo::make` whose heading links its source at line 3.
const MAKE: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>make in demo - Rust</title></head><body class="rustdoc fn"><main>"#,
    r#"<section id="main-content" class="content"><div class="main-heading">"#,
    r#"<span class="sub-heading"><a class="src" href="../src/demo/lib.rs.html#3">Source</a>"#,
    r#"</span></div><pre class="rust item-decl"><code>pub fn make()</code></pre>"#,
    r#"</section></main></body></html>"#
);

/// The source page of `src/lib.rs`, with `code` as its lines.
fn source(code: &[&str]) -> String {
    let body: String = code
        .iter()
        .enumerate()
        .map(|(at, line)| format!("<a href=#{0} id={0} data-nosnippet>{0}</a>{line}\n", at + 1))
        .collect();
    format!(
        r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc"><meta name="description" content="Source of the Rust file `src/lib.rs`."><title>lib.rs - source</title></head><body class="rustdoc source"><pre><code>{body}</code></pre></body></html>"#
    )
}

/// A function whose source line has `#[must_use]` above it gains the modifier, read from the
/// source page, since its item page does not show the attribute.
#[test]
fn a_function_under_a_must_use_attribute_gains_the_modifier() {
    let page = source(&["// header", "#[must_use]", "pub fn make() {}"]);
    let snapshot = adapt_html(&[CRATE, MAKE, &page]).unwrap();
    let make = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "demo::make")
        .unwrap();
    assert!(make.modifiers.iter().any(|m| m == "must_use"));
}

/// A function whose source line has no attribute above it gains no modifier.
#[test]
fn a_function_with_no_attribute_in_its_source_gains_no_modifier() {
    let page = source(&["// header", "#[inline]", "pub fn make() {}"]);
    let snapshot = adapt_html(&[CRATE, MAKE, &page]).unwrap();
    let make = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "demo::make")
        .unwrap();
    assert!(!make.modifiers.iter().any(|m| m == "must_use"));
}

/// The page of a function `demo::systemd::restart_me`, a re-export of `service::systemd`, so its
/// heading links the sources of the crate `service`.
const RESTART: &str = concat!(
    r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"#,
    r#"<title>restart_me in demo::systemd - Rust</title></head>"#,
    r#"<body class="rustdoc fn"><main>"#,
    r#"<section id="main-content" class="content"><div class="main-heading">"#,
    r#"<span class="sub-heading"><a class="src" href="../../src/service/systemd.rs.html#58">"#,
    r#"Source</a></span></div><pre class="rust item-decl"><code>pub fn restart_me()</code>"#,
    r#"</pre></section></main></body></html>"#
);

/// An item that another crate declares is located in that crate's file, and marked with the crate.
#[test]
fn a_re_exported_item_is_located_where_the_other_crate_declares_it() {
    let snapshot = adapt_html(&[CRATE, RESTART]).unwrap();
    let item = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "demo::systemd::restart_me")
        .unwrap();
    let at = item.location.clone().unwrap();
    assert_eq!((at.file.as_str(), at.line), ("src/systemd.rs", Some(58)));
    assert_eq!(item.ext.get("location_crate"), Some(&"service".into()));
}

/// The page of a struct `demo::Assoc` whose inherent impl has the constant `pub const GONE`.
const ASSOC: &str = concat!(
    r##"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc">"##,
    r##"<title>Assoc in demo - Rust</title></head><body class="rustdoc struct"><main>"##,
    r##"<section id="main-content" class="content"><pre class="rust item-decl"><code>"##,
    r##"pub struct Assoc;</code></pre><div id="implementations-list"><details class="toggle "##,
    r##"implementors-toggle" open><summary><section id="impl-Assoc" class="impl"><h3 "##,
    r##"class="code-header">impl Assoc</h3></section></summary><div class="impl-items">"##,
    r##"<section id="associatedconstant.GONE" class="associatedconstant"><h4 "##,
    r##"class="code-header">pub const <a href="#associatedconstant.GONE" class="constant">GONE"##,
    r##"</a>: u32 = 1</h4></section></div></details></div></section></main></body></html>"##
);

/// An associated constant of an inherent impl is named by its own name, not by its `pub`.
#[test]
fn an_inherent_associated_constant_keeps_its_own_name() {
    let snapshot = adapt_html(&[CRATE, ASSOC]).unwrap();
    let konst = snapshot
        .symbols
        .iter()
        .find(|s| s.id == "demo::Assoc::GONE")
        .unwrap();
    assert_eq!(konst.name, "GONE");
    assert_eq!(konst.value.as_deref(), Some("1"));
}
