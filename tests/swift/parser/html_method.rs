//! Parser-level Swift tests: DocC HTML pages through the public adapter entry points.

use crate::common::*;
use breakdance::languages::swift::parser::adapt_html;
use breakdance::model::*;

#[test]
fn html_method_page_gives_labels_defaults_and_return() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let user = docc_page("lib/user", &["Lib"], "Structure", "User", "", "");
    let body = format!(
        r#"<div class="summary-section availability"><span
        class="platform">macOS 12.0+</span></div>{}<div class="primary-content"><div
        class="content"><p>Greets someone.</p></div></div>"#,
        html_decl(GREET_TOKENS)
    );
    let greet = docc_page(
        "lib/user/greet%28_%3Atimes%3A%29",
        &["Lib", "User"],
        "Instance Method",
        "greet(_:times:)",
        "",
        &body,
    );
    let s = adapt_html(&[&module, &user, &greet]).unwrap();
    let g = html_symbol(&s, "Lib.User.greet(_:times:)");
    assert_eq!(g.kind, Kind::Method);
    assert_eq!(g.visibility, Visibility::Public);
    let sig = g.signature.as_ref().expect("callable signature");
    assert_eq!(
        sig.params
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["other", "times"]
    );
    assert_eq!(
        sig.params[0].ty.as_ref().map(|t| t.text.as_str()),
        Some("String")
    );
    assert_eq!(sig.params[1].default.as_deref(), Some("1"));
    assert_eq!(
        sig.returns.as_ref().map(|t| t.text.as_str()),
        Some("String")
    );
    assert_eq!(sig.throws.len(), 1);
    assert_eq!(g.docs.as_deref(), Some("Greets someone."));
    assert_eq!(g.ext["html_key"], "Lib/User/greet(_:times:)");
    assert!(!g.ext.contains_key("usr"), "HTML has no USR");
    assert_eq!(s.source.tool, "docc-html");
    assert!(s.symbols.iter().any(|x| x.ext.contains_key("html_gaps")));
}
