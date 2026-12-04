//! Shared fixtures and snapshot helpers for the Swift integration tests.

use super_ast::model::*;

/// A rendered DocC page: breadcrumb `crumbs`, eyebrow, title, the badge after the title, and
/// `body` (the content of `<main>` after the title block).
pub fn docc_page(
    url: &str,
    crumbs: &[&str],
    eyebrow: &str,
    title: &str,
    badge: &str,
    body: &str,
) -> String {
    let items: String = crumbs
        .iter()
        .map(|c| {
            format!(
                r#"<li class="nav-menu-item hierarchy-item"><a class="parent item"
                href="/documentation/x">{c}</a></li>"#
            )
        })
        .collect();
    format!(
        r#"<html><head><meta property="og:url"
        content="https://docs.example/documentation/{url}/"></head><body><main><ul>{items}<li
        class="nav-menu-item hierarchy-item"><span
        class="current item">{title}</span>{badge}</li></ul><div class="topictitle"><span
        class="eyebrow">{eyebrow}</span><h1
        class="title"><span>{title}</span></h1></div>{body}</main></body></html>"#
    )
}

pub fn html_decl(tokens: &str) -> String {
    format!(
        r#"<section class="declaration"><pre class="source"><code>{tokens}</code></pre></section>"#
    )
}

pub const GREET_TOKENS: &str = concat!(
    r#"<span class="token-keyword">func</span> <span "#,
    r#"class="token-identifier">greet</span>(<span "#,
    r#"class="token-externalParam">_</span> <span "#,
    r#"class="token-internalParam">other</span>: <span "#,
    r#"class="type-identifier-link"><span>String</span></span>, <span "#,
    r#"class="token-externalParam">times</span>: <span "#,
    r#"class="type-identifier-link"><span>Int</span></span> = 1) <span "#,
    r#"class="token-keyword">throws</span> -&gt; <span "#,
    r#"class="type-identifier-link"><span>String</span></span>"#
);

pub fn html_symbol<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("no symbol {id}"))
}
