//! Parser-level Swift tests: DocC HTML pages through the public adapter entry points.

use crate::common::*;
use breakdance::languages::swift::parser::adapt_html;
use breakdance::model::*;

#[test]
fn html_conformances_resolve_to_builtin_and_local_types() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let store = docc_page("lib/store", &["Lib"], "Protocol", "Store", "", "");
    let conforms = concat!(
        r#"<section class="contenttable"><div class="contenttable-section"><div "#,
        r#"class="section-title"><h3 class="contenttable-title">Conforms To</h3>"#,
        r#"</div><div class="section-content"><ul><li class="relationships-item">"#,
        r#"<code>Swift<wbr>.Equatable</code></li><li class="relationships-item">"#,
        r#"<a href="/documentation/lib/store"><code>Store</code></a></li></ul>"#,
        r#"</div></div></section>"#
    );
    let tag = docc_page("lib/tag", &["Lib"], "Structure", "Tag", "", conforms);
    let s = adapt_html(&[&module, &store, &tag]).unwrap();
    let t = html_symbol(&s, "Lib.Tag");
    let got: Vec<(&str, Option<&str>)> = t
        .supertypes
        .iter()
        .map(|x| (x.ty.text.as_str(), x.ty.target.as_deref()))
        .collect();
    assert_eq!(
        got,
        [("Store", Some("Lib.Store")), ("Swift.Equatable", None)]
    );
    assert_eq!(t.supertypes[0].ty.origin, Origin::Internal);
    assert_eq!(t.supertypes[1].ty.origin, Origin::Builtin);
}

#[test]
fn html_case_title_drops_its_container_prefix() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let mode = docc_page("lib/mode", &["Lib"], "Enumeration", "Mode", "", "");
    let fast = docc_page(
        "lib/mode/fast",
        &["Lib", "Mode"],
        "Case",
        "Mode.fast",
        "",
        &html_decl(
            r#"<span class="token-keyword">case</span> <span class="token-identifier">fast</span>"#,
        ),
    );
    let s = adapt_html(&[&module, &mode, &fast]).unwrap();
    let c = html_symbol(&s, "Lib.Mode.fast");
    assert_eq!(c.kind, Kind::EnumCase);
    assert_eq!(c.parent.as_deref(), Some("Lib.Mode"));
}
