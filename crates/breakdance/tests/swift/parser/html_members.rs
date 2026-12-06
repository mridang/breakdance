//! Parser-level Swift tests: DocC HTML pages through the public adapter entry points.

use crate::common::*;
use breakdance::languages::swift::parser::adapt_html;

#[test]
fn html_deprecated_badge_marks_only_its_own_page() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let user = docc_page(
        "lib/user",
        &["Lib"],
        "Structure",
        "User",
        "",
        concat!(
            r#"<section class="contenttable"><div class="contenttable-section"><div "#,
            r#"class="section-title"><h3 class="contenttable-title">Type Methods</h3>"#,
            r#"</div><div class="section-content"><a class="link" "#,
            r#"href="/documentation/lib/user/old%28%29"><code>old()</code></a><span "#,
            r#"class="badge badge-deprecated">Deprecated</span></div></div></section>"#
        ),
    );
    let old = docc_page(
        "lib/user/old%28%29",
        &["Lib", "User"],
        "Type Method",
        "old()",
        r#"<span class="badge badge-deprecated">Deprecated</span>"#,
        &html_decl(concat!(
            r#"<span class="token-keyword">static</span> <span "#,
            r#"class="token-keyword">func</span> <span "#,
            r#"class="token-identifier">old</span>()"#
        )),
    );
    let s = adapt_html(&[&module, &user, &old]).unwrap();
    assert!(html_symbol(&s, "Lib.User.old()").deprecated.is_some());
    assert!(html_symbol(&s, "Lib.User").deprecated.is_none());
}

#[test]
fn html_required_member_is_a_protocol_requirement() {
    let module = docc_page("lib", &[], "Framework", "Lib", "", "");
    let store = docc_page("lib/store", &["Lib"], "Protocol", "Store", "", "");
    let save = docc_page(
        "lib/store/save%28_%3A%29",
        &["Lib", "Store"],
        "Instance Method",
        "save(_:)",
        "",
        &format!(
            r#"{}<div class="primary-content"><div class="description"><p
            class="requirement-metadata"><strong>Required</strong></p></div></div>"#,
            html_decl(concat!(
                r#"<span class="token-keyword">func</span> <span "#,
                r#"class="token-identifier">save</span>(<span "#,
                r#"class="token-externalParam">_</span> <span "#,
                r#"class="token-internalParam">item</span>: <span "#,
                r#"class="type-identifier-link"><span>Item</span></span>)"#
            ))
        ),
    );
    let s = adapt_html(&[&module, &store, &save]).unwrap();
    let m = html_symbol(&s, "Lib.Store.save(_:)");
    assert_eq!(m.parent.as_deref(), Some("Lib.Store"));
    assert_eq!(m.ext["protocol_requirement"], "required");
}
