//! html parser tests: html_rejects_input_that_is_not_rustdoc, html_skips_the_all_items_page.

use crate::common::*;
use breakdance::languages::rust::adapt_html;

#[test]
fn html_rejects_input_that_is_not_rustdoc() {
    let e = adapt_html(&[]).unwrap_err().to_string();
    assert!(e.contains("no rustdoc HTML pages"), "{e}");
    let e = adapt_html(&["<html><body>plain</body></html>"])
        .unwrap_err()
        .to_string();
    assert!(e.contains("no rustdoc HTML pages"), "{e}");
    let module = rd_page("mod", "demo::inner - Rust", "");
    let e = adapt_html(&[&module]).unwrap_err().to_string();
    assert!(e.contains("crate root"), "{e}");
}

#[test]
fn html_skips_the_all_items_page() {
    let root = rd_page("mod crate", "demo - Rust", "");
    let all = rd_page(
        "mod",
        "List of all items in this crate - Rust",
        "<h1>All</h1>",
    );
    let s = adapt_html(&[&root, &all]).unwrap();
    assert_eq!(s.symbols.len(), 1);
    assert_eq!(s.symbols[0].id, "demo");
}
