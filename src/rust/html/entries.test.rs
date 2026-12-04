//! Unit tests for `entries`, kept beside the code they check.

use super::*;
use crate::base::html::{Dialect, Page as Doc};

const CRATE: &str = r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc"><title>demo - Rust</title></head><body class="rustdoc mod crate"></body></html>"#;
const FN: &str = r#"<!DOCTYPE html><html><head><meta name="generator" content="rustdoc"><title>run in demo - Rust</title></head><body class="rustdoc fn"><pre class="rust item-decl"><code>pub fn run()</code></pre></body></html>"#;

fn read(text: &str) -> Vec<crate::base::html::Entry<RustSig>> {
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
        ("fn", "demo::run", "run")
    );
}

#[test]
fn the_crate_root_keeps_its_kind_in_the_extras() {
    let e = read(CRATE).remove(0);
    assert_eq!(e.extra.get("rust_kind").unwrap(), "crate");
}

#[test]
fn symbols_round_trip_through_an_entry() {
    let symbols = symbols_of(read(FN).remove(0));
    assert_eq!(symbols.len(), 1);
    assert_eq!(symbols[0].id, "demo::run");
}
