//! Module pages read as HTML: the members, their dotted paths and the pages that are skipped.

use crate::common::*;
use breakdance::languages::python::parser::adapt_html;
use breakdance::model::*;

#[test]
fn html_pages_give_every_module_member_with_its_dotted_path() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    assert_eq!(s.package, "pkg");
    assert_eq!(s.source.tool, "mkdocstrings-python (html)");
    for id in [
        "pkg.LIMIT",
        "pkg.pos",
        "pkg.spread",
        "pkg.Base",
        "pkg.Base.method",
        "pkg.Base.build",
        "pkg.Base.size",
        "pkg.sub",
        "pkg.sub.f",
    ] {
        get(&s, id);
    }
    assert_eq!(get(&s, "pkg.LIMIT").kind, Kind::Constant);
    assert_eq!(get(&s, "pkg.LIMIT").ty.as_ref().unwrap().text, "int");
    assert_eq!(get(&s, "pkg.LIMIT").value.as_deref(), Some("5"));
}

#[test]
fn html_symbols_list_what_the_page_cannot_give() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    assert!(!s.symbols.is_empty());
    for sym in &s.symbols {
        let missing = sym.ext["htmlMissing"].as_array().unwrap();
        assert!(missing.iter().any(|m| m == "decorators"), "{}", sym.id);
        assert!(missing.iter().any(|m| m == "exports"), "{}", sym.id);
    }
}

#[test]
fn html_docstring_is_rendered_text_without_tables_or_titles() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    assert_eq!(get(&s, "pkg.Base.method").docs.as_deref(), Some("Do it."));
    assert_eq!(get(&s, "pkg").docs.as_deref(), Some("Module doc."));
}

#[test]
fn html_submodule_page_nests_under_its_package_and_pages_without_modules_are_skipped() {
    let sub_only = r##"<div class="doc doc-object doc-module"><a id="pkg.sub"></a><h1>pkg.sub</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-function"><h2 id="pkg.sub.f"
class="doc doc-heading"><code>f()</code></h2></div>
</div></div></div>"##;
    let s = adapt_html(&[sub_only, "<html><body><h1>404</h1></body></html>"]).unwrap();
    assert_eq!(s.package, "pkg");
    assert_eq!(get(&s, "pkg.sub.f").kind, Kind::Function);
    assert_eq!(get(&s, "pkg").kind, Kind::Package);
}

#[test]
fn html_input_without_a_module_page_is_an_error() {
    let e = adapt_html(&["<html><body><h1>404</h1></body></html>"]).unwrap_err();
    assert!(
        e.to_string()
            .contains("no mkdocstrings-python module pages"),
        "{e}"
    );
    assert!(adapt_html(&[]).is_err());
}
