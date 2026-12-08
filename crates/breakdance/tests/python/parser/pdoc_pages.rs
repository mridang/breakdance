//! Module pages pdoc 15 writes, read as HTML through the same entry point as mkdocstrings pages.

use crate::common::*;
use breakdance::languages::python::parser::adapt_html;
use breakdance::model::*;

const PDOC_PAGE: &str = include_str!("../../fixtures/python/samples/pdoc/richpkg.html");

const PDOC_REDIRECT: &str = r#"<!doctype html><html><head><meta http-equiv="refresh" content="0; url=./richpkg.html"/></head></html>"#;

#[test]
fn pdoc_pages_give_every_module_member_with_its_dotted_path() {
    let s = adapt_html(&[PDOC_PAGE]).unwrap();
    assert_eq!(s.package, "richpkg");
    assert_eq!(s.source.tool, "pdoc (html)");
    for id in [
        "richpkg.LIMIT",
        "richpkg.helper",
        "richpkg.Base",
        "richpkg.Base.make",
        "richpkg.Base.size",
        "richpkg.Point.x",
    ] {
        get(&s, id);
    }
}

#[test]
fn pdoc_classmethod_reads_as_a_method_with_its_constructor_receiver() {
    let s = adapt_html(&[PDOC_PAGE]).unwrap();
    assert_eq!(get(&s, "richpkg.Base.make").kind, Kind::Method);
    assert_eq!(get(&s, "richpkg.Point.__init__").kind, Kind::Constructor);
}

#[test]
fn pdoc_redirect_page_beside_the_module_page_is_skipped() {
    let s = adapt_html(&[PDOC_REDIRECT, PDOC_PAGE]).unwrap();
    assert_eq!(s.package, "richpkg");
}

#[test]
fn pdoc_input_without_a_module_page_is_an_error() {
    let e = adapt_html(&[r#"<meta name="generator" content="pdoc 15.0.4"/>"#]).unwrap_err();
    assert!(e.to_string().contains("no pdoc module pages"), "{e}");
}
