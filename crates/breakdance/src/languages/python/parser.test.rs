use super::*;

/// The meta tag pdoc 15 writes in the head of every module page.
const PDOC_PAGE: &str =
    r#"<html><head><meta name="generator" content="pdoc 15.0.4"/></head></html>"#;

/// A page the mkdocstrings-python handler renders, which names no generator.
const MKDOCSTRINGS_PAGE: &str =
    r#"<html><body><div class="doc doc-object doc-module"></div></body></html>"#;

#[test]
fn page_with_the_pdoc_meta_tag_is_read_as_pdoc() {
    assert_eq!(Generator::of(PDOC_PAGE), Generator::Pdoc);
}

#[test]
fn page_without_the_pdoc_meta_tag_is_read_as_mkdocstrings() {
    assert_eq!(Generator::of(MKDOCSTRINGS_PAGE), Generator::Mkdocstrings);
}

#[test]
fn set_of_pages_is_pdoc_when_any_page_names_pdoc() {
    let pages = ["<html></html>", PDOC_PAGE];
    assert_eq!(Generator::of_pages(&pages), Generator::Pdoc);
}

#[test]
fn set_of_pages_without_pdoc_is_mkdocstrings() {
    let pages = [MKDOCSTRINGS_PAGE, "<html></html>"];
    assert_eq!(Generator::of_pages(&pages), Generator::Mkdocstrings);
}
