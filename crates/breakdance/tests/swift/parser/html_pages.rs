//! Parser-level Swift tests: DocC HTML pages through the public adapter entry points.

use crate::common::*;
use breakdance::languages::swift::parser::adapt_html;

#[test]
fn html_skips_collections_and_needs_a_symbol_page() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let collection = docc_page("lib/things", &["Lib"], "API Collection", "Things", "", "");
    let tag = docc_page("lib/tag", &["Lib"], "Structure", "Tag", "", "");
    let s = adapt_html(&[&module, &collection, &tag]).unwrap();
    assert_eq!(
        s.symbols.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        ["Lib.Tag"]
    );
}

#[test]
fn html_generic_parameters_and_where_clause_become_type_params() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let tokens = concat!(
        r#"<span class="token-keyword">func</span> <span "#,
        r#"class="token-identifier">h</span>&lt;<span "#,
        r#"class="token-genericParameter">T</span>&gt;(<span "#,
        r#"class="token-externalParam">_</span> <span "#,
        r#"class="token-internalParam">t</span>: <span "#,
        r#"class="type-identifier-link"><span>T</span></span>) -&gt; <span "#,
        r#"class="type-identifier-link"><span>T</span></span> where T : Hashable"#
    );
    let h = docc_page(
        "lib/h(_:)",
        &["Lib"],
        "Function",
        "h(_:)",
        "",
        &html_decl(tokens),
    );
    let s = adapt_html(&[&module, &h]).unwrap();
    let f = html_symbol(&s, "Lib.h(_:)");
    assert_eq!(f.type_params.len(), 1);
    assert_eq!(f.type_params[0].name, "T");
    let bounds: Vec<&str> = f.type_params[0]
        .bounds
        .iter()
        .map(|b| b.text.as_str())
        .collect();
    assert_eq!(bounds, ["Hashable"]);
}

#[test]
fn html_module_without_public_api_is_empty_and_no_pages_is_an_error() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let s = adapt_html(&[&module]).unwrap();
    assert!(s.symbols.is_empty());
    assert_eq!(s.package, "Lib");
    assert!(adapt_html(&[]).is_err());
}

#[test]
fn a_member_of_a_nested_type_is_named_under_its_containers_once() {
    let outer = docc_page("lib/renderer", &["Lib"], "Enumeration", "Renderer", "", "");
    let style = docc_page(
        "lib/renderer/style",
        &["Lib", "Renderer"],
        "Structure",
        "Renderer.Style",
        "",
        "",
    );
    let quality = docc_page(
        "lib/renderer/style/quality",
        &["Lib", "Renderer", "Renderer.Style"],
        "Instance Property",
        "quality",
        "",
        "",
    );
    let s = adapt_html(&[&outer, &style, &quality]).unwrap();
    let ids: Vec<&str> = s.symbols.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "Lib.Renderer",
            "Lib.Renderer.Style",
            "Lib.Renderer.Style.quality"
        ]
    );
    let member = s
        .symbols
        .iter()
        .find(|x| x.id.ends_with("quality"))
        .unwrap();
    assert_eq!(member.parent.as_deref(), Some("Lib.Renderer.Style"));
}
