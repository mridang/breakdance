//! Anchors of a phpDocumentor HTML page: the class name, the member kind and visibility, the
//! docblock summary and the `found in` location.

use scraper::{ElementRef, Html};
use serde_json::{Value, json};

use super::select::*;

/// FQCN from the class's own heading anchor (`a.headerlink` to `classes/Ns-Cls.html#...`).
pub(crate) fn page_fqcn(doc: &Html) -> Option<String> {
    doc.select(&sel("a.headerlink")).find_map(|a| {
        let href = a.value().attr("href")?;
        let rest = href.strip_prefix("classes/")?;
        let stem = rest.split('.').next()?;
        (!stem.is_empty()).then(|| stem.replace('-', "\\"))
    })
}

/// The kind of a member article, from its `-method`, `-property` or `-constant` token.
pub(crate) fn member_kind(e: &ElementRef) -> Option<&'static str> {
    ["method", "property", "constant"]
        .into_iter()
        .find(|k| has(e, &format!("-{k}")))
        .map(|k| match k {
            "method" => "method",
            "property" => "property",
            _ => "constant",
        })
}

/// The visibility of a member article, from its token, and `public` when it has none.
pub(crate) fn visibility(e: &ElementRef) -> &'static str {
    ["public", "protected", "private"]
        .into_iter()
        .find(|v| has(e, &format!("-{v}")))
        .unwrap_or("public")
}

/// The namespace of a function article, from its heading link `namespaces/<slug>.html#...`. The
/// global namespace is the slug `default` and is read as empty. The slug is lower case, with `-`
/// for `\`. Without this, functions of one short name in two namespaces would collapse into one.
pub(crate) fn namespace_of(art: &ElementRef) -> Option<String> {
    let href = art
        .select(&sel("a.headerlink"))
        .next()?
        .value()
        .attr("href")?;
    let slug = href.strip_prefix("namespaces/")?.split(".html").next()?;
    Some(match slug {
        "default" => String::new(),
        slug => slug.replace('-', "\\"),
    })
}

/// The summary of an element as a docblock string, or `null` when the summary is empty.
pub(crate) fn doc_comment(e: Option<ElementRef>) -> Value {
    match e.map(norm_text).filter(|s| !s.is_empty()) {
        Some(s) => json!(format!("/** {s} */")),
        None => Value::Null,
    }
}

/// The file and line an element was found in, from its `found in` aside.
pub(crate) fn found_in(e: Option<ElementRef>) -> (Option<String>, Option<u64>) {
    let Some(e) = e else { return (None, None) };
    let file = e
        .select(&sel(".phpdocumentor-element-found-in__file"))
        .next()
        .and_then(|f| f.value().attr("title").map(str::to_string));
    let line = e
        .select(&sel(".phpdocumentor-element-found-in__line"))
        .next()
        .and_then(|l| norm_text(l).parse::<u64>().ok());
    (file, line)
}
