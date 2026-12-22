//! Shared fixtures and snapshot helpers for the Swift integration tests.

use breakdance::ir::load::load;
use breakdance::ir::rule::{Finding, SnapshotPair};
use breakdance::ir::rules;
use breakdance::languages::swift::parser::{adapt_html, adapt_json};
use breakdance::model::*;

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

/// Every finding of the Swift rules and of the complete comparison, with each side read from its
/// DocC pages: the path `ir import --format html` and `ir check` take.
pub fn html_findings(old: &[&str], new: &[&str]) -> Vec<Finding> {
    findings(&adapt_html(old).unwrap(), &adapt_html(new).unwrap())
}

/// The same as `html_findings`, with each side read from its DocC archive documents.
pub fn json_findings(old: &[&str], new: &[&str]) -> Vec<Finding> {
    findings(&adapt_json(old).unwrap(), &adapt_json(new).unwrap())
}

/// Every finding of the Swift rules and of the complete comparison of two snapshots.
fn findings(old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
    let mut conn = rusqlite::Connection::open_in_memory().unwrap();
    let pair = SnapshotPair {
        old: load(&mut conn, old).unwrap(),
        new: load(&mut conn, new).unwrap(),
    };
    let mut findings = Vec::new();
    for rule in rules::for_language("swift").unwrap() {
        for finding in rule.check(&conn, pair).unwrap() {
            assert_eq!(finding.facts.missing(), Vec::<&str>::new(), "{}", rule.id());
            assert!(rule.codes().contains(&finding.facts.code), "{}", rule.id());
            findings.push(finding);
        }
    }
    let unexplained = rules::unexplained("swift", &conn, pair, &findings).unwrap();
    findings.extend(unexplained);
    findings
}

/// A declaration's code as DocC renders it, from `(class, spelling)` pairs: `keyword`,
/// `identifier`, `attribute`, `externalParam`, `genericParameter` and `typeIdentifier` tokens get
/// their classes, and any other class is plain text.
pub fn tokens(pairs: &[(&str, &str)]) -> String {
    let spans: String = pairs
        .iter()
        .map(|(kind, text)| {
            let text = text.replace('&', "&amp;").replace('<', "&lt;");
            match *kind {
                "typeIdentifier" => {
                    format!(r#"<span class="type-identifier-link"><span>{text}</span></span>"#)
                }
                "text" => format!("<span>{text}</span>"),
                kind => format!(r#"<span class="token-{kind}">{text}</span>"#),
            }
        })
        .collect();
    html_decl(&spans)
}

/// The page of the module `Lib`, the same on both sides.
pub fn lib_module() -> String {
    docc_page("lib", &[], "Framework", "Lib", "", "")
}

/// The page of a symbol of the module `Lib`: `path` names its containers and then itself, `eyebrow`
/// is the kind DocC prints above the title and `declaration` is its tokens.
pub fn lib_page(path: &[&str], eyebrow: &str, declaration: &str) -> String {
    let (name, containers) = path.split_last().expect("a name");
    let crumbs: Vec<&str> = ["Lib"]
        .into_iter()
        .chain(containers.iter().copied())
        .collect();
    let url = path.iter().fold("lib".to_string(), |url, part| {
        format!("{url}/{}", part.to_lowercase())
    });
    docc_page(&url, &crumbs, eyebrow, name, "", declaration)
}

/// The same as `html_findings`, for pages held as owned strings.
pub fn page_findings(old: &[String], new: &[String]) -> Vec<Finding> {
    let (old, new): (Vec<&str>, Vec<&str>) = (
        old.iter().map(String::as_str).collect(),
        new.iter().map(String::as_str).collect(),
    );
    html_findings(&old, &new)
}

/// The module `Lib` with a structure `W` and a member of it, as the pages of one side. `member` is
/// the member's title, `eyebrow` its kind and `declaration` its tokens.
pub fn lib_struct_with(member: &str, eyebrow: &str, declaration: &[(&str, &str)]) -> Vec<String> {
    let owner = tokens(&[("keyword", "struct"), ("text", " "), ("identifier", "W")]);
    vec![
        lib_module(),
        lib_page(&["W"], "Structure", &owner),
        lib_page(&["W", member], eyebrow, &tokens(declaration)),
    ]
}

/// The render JSON of a page of the module `Lib`, as an archive keeps it: `path` names the
/// containers and then the symbol, `role` is its role heading, `declaration` its tokens, and
/// `metadata` the entries to add to the page's metadata, such as `platforms` or `conformance`.
pub fn render_page(
    path: &[&str],
    role: &str,
    declaration: &[(&str, &str)],
    metadata: serde_json::Value,
) -> String {
    use serde_json::{Value, json};
    let url = |n: usize| {
        let parts: Vec<&str> = path.iter().take(n).copied().collect();
        std::iter::once("doc://lib/documentation/Lib")
            .chain(parts)
            .collect::<Vec<_>>()
            .join("/")
    };
    let ancestors: Vec<String> = (0..path.len()).map(url).collect();
    let tokens: Vec<Value> = declaration
        .iter()
        .map(|(kind, text)| json!({"kind": kind, "text": text}))
        .collect();
    let mut meta = json!({
        "roleHeading": role,
        "title": path.last().copied().unwrap_or("Lib"),
    });
    if let (Some(base), Some(extra)) = (meta.as_object_mut(), metadata.as_object()) {
        base.extend(extra.clone());
    }
    json!({
        "identifier": {"interfaceLanguage": "swift", "url": url(path.len())},
        "metadata": meta,
        "hierarchy": {"paths": [ancestors]},
        "primaryContentSections": [{
            "kind": "declarations",
            "declarations": [{"languages": ["swift"], "tokens": tokens}],
        }],
    })
    .to_string()
}

/// The module page of `Lib` as render JSON.
pub fn render_module() -> String {
    render_page(&[], "Framework", &[], serde_json::json!({"title": "Lib"}))
}

/// The same as `json_findings`, for documents held as owned strings.
pub fn doc_findings(old: &[String], new: &[String]) -> Vec<Finding> {
    let (old, new): (Vec<&str>, Vec<&str>) = (
        old.iter().map(String::as_str).collect(),
        new.iter().map(String::as_str).collect(),
    );
    json_findings(&old, &new)
}
