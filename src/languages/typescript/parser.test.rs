//! Unit tests for `parser`, kept beside the code they check.

use super::*;

#[test]
fn pages_without_a_declaration_title_are_refused() {
    let err = adapt_html(&["<html><body><h1>Hello</h1></body></html>"]).unwrap_err();
    assert!(err.to_string().contains("no TypeDoc declaration page"));
}

#[test]
fn a_declaration_page_gives_a_typedoc_snapshot() {
    let page = r#"<html><body><a class="title">pkg</a><div class="col-content"><div
class="tsd-page-title"><h1>Class Store</h1></div></div></body></html>"#;
    let s = adapt_html(&[page]).unwrap();
    assert_eq!(
        (s.language.as_str(), s.package.as_str()),
        ("typescript", "pkg")
    );
    assert_eq!(s.source.tool, "typedoc");
    assert_eq!(s.symbols[0].id, "Store");
}

#[test]
fn the_parser_accepts_only_html() {
    assert!(TypescriptParser.parse(InputFormat::Xml, &[]).is_err());
}
