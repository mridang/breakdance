//! Shared fixtures and snapshot helpers for the Swift integration tests.

use super_ast::model::*;

pub const COMPOSE: &str =
    include_str!("../fixtures/swift/samples/TestcontainersCompose.symbols.json");

pub const CORE: &str =
    include_str!("../fixtures/swift/samples/TestcontainersCore.symbols.trimmed.json");

pub const LEAKDEMO: &str = include_str!("../fixtures/swift/samples/leakdemo.json");

pub const EXT_GRAPH: &str = r#"{
  "metadata":{"formatVersion":{"major":0,"minor":6,"patch":0},"generator":"x"},
  "module":{"name":"TestcontainersCompose"},
  "symbols":[
    {"kind":{"identifier":"swift.method"},"identifier":{"precise":"s:ext1"},
     "pathComponents":["String","shout()"],"accessLevel":"public",
     "swiftExtension":{"extendedModule":"Swift","typeKind":"swift.struct"},
     "declarationFragments":[{"kind":"keyword","spelling":"func"},{"kind":"text","spelling":" "},
       {"kind":"identifier","spelling":"shout"},{"kind":"text","spelling":"() -> "},
       {"kind":"typeIdentifier","spelling":"String","preciseIdentifier":"s:SS"}],
     "availability":[{"domain":"iOS","introduced":{"major":13},"deprecated":{"major":15,"minor":1},
       "message":"use loud()","obsoleted":{"major":17}}]},
    {"kind":{"identifier":"swift.property"},"identifier":{"precise":"s:synth::SYNTHESIZED::x"},
     "pathComponents":["String","hashValue"],"accessLevel":"public","declarationFragments":[]}
  ],
  "relationships":[
    {"kind":"memberOf","source":"s:ext1","target":"s:SS"},
    {"kind":"memberOf","source":"s:synth::SYNTHESIZED::x","target":"s:SS"}
  ]}"#;

pub fn find<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

pub fn all_type_refs(s: &Snapshot) -> Vec<&TypeRef> {
    let mut out = Vec::new();
    for sym in &s.symbols {
        out.extend(sym.ty.iter());
        out.extend(sym.supertypes.iter().map(|t| &t.ty));
        if let Some(sig) = &sym.signature {
            out.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
            out.extend(sig.returns.iter());
            out.extend(sig.throws.iter());
        }
    }
    out
}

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
                r#"<li class="nav-menu-item hierarchy-item"><a class="parent item" href="/documentation/x">{c}</a></li>"#
            )
        })
        .collect();
    format!(
        r#"<html><head><meta property="og:url" content="https://docs.example/documentation/{url}/"></head><body><main><ul>{items}<li class="nav-menu-item hierarchy-item"><span class="current item">{title}</span>{badge}</li></ul><div class="topictitle"><span class="eyebrow">{eyebrow}</span><h1 class="title"><span>{title}</span></h1></div>{body}</main></body></html>"#
    )
}

pub fn html_decl(tokens: &str) -> String {
    format!(
        r#"<section class="declaration"><pre class="source"><code>{tokens}</code></pre></section>"#
    )
}

pub const GREET_TOKENS: &str = r#"<span class="token-keyword">func</span> <span class="token-identifier">greet</span>(<span class="token-externalParam">_</span> <span class="token-internalParam">other</span>: <span class="type-identifier-link"><span>String</span></span>, <span class="token-externalParam">times</span>: <span class="type-identifier-link"><span>Int</span></span> = 1) <span class="token-keyword">throws</span> -&gt; <span class="type-identifier-link"><span>String</span></span>"#;

pub fn html_symbol<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("no symbol {id}"))
}
