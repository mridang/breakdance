//! Shared fixtures and helpers for the .NET parser tests.

use breakdance::languages::dotnet::parser::adapt_html;
use breakdance::model::*;

pub fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

/// A real `docfx build` page for `Rich.Repo<T>` (generic, abstract, nullable members).
pub const REPO_PAGE: &str =
    include_str!("../../fixtures/dotnet/samples/docfx-html/Rich.Repo-1.html");

/// A minimal DocFX type page: its title, namespace and syntax, then `body`.
pub fn type_page(kind_word: &str, name: &str, uid: &str, decl: &str, body: &str) -> String {
    format!(
        r#"<html><body><article class="content wrap" id="_content" data-uid="{uid}">
<h1 id="t" data-uid="{uid}" class="text-break">{kind_word} {name}</h1>
<h6><strong>Namespace</strong>: <a class="xref" href="Lib.html">Lib</a></h6>
<h6><strong>Assembly</strong>: Lib.dll</h6>
<h5 id="t_syntax">Syntax</h5>
<div class="codewrapper"><pre><code class="lang-csharp hljs">{decl}</code></pre></div>
{body}
</article></body></html>"#
    )
}

/// One member heading with its declaration, as DocFX writes it.
pub fn member_block(uid: &str, decl: &str) -> String {
    format!(
        r#"<h4 id="m" data-uid="{uid}">Name</h4>
<h5 class="declaration">Declaration</h5>
<div class="codewrapper"><pre><code class="lang-csharp hljs">{decl}</code></pre></div>"#
    )
}

pub fn html_snapshot(pages: &[&str]) -> Snapshot {
    adapt_html(pages).unwrap()
}
