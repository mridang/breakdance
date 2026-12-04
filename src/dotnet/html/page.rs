//! Reads one DocFX type page into its raw page record.

use super::header::{page_header, page_inheritance};
use super::links::page_links;
use super::sections::page_sections;
use super::text::first;
use super::types::Page;
use crate::base::html::{Page as Document, Source};

/// Reads one type page. Returns `None` for pages that are not a type (namespace, toc,
/// index).
pub(crate) fn page(source: &str) -> Option<Page> {
    let doc = Document::parse(source);
    let article = *doc.select("article.content").ok()?.first()?;
    let uid = article.value().attr("data-uid")?.to_string();
    let title = Source::Text.read(first(article, "h1")?);
    let kind = match title.split_once(' ').map_or(title.as_str(), |(k, _)| k) {
        "Class" => "class",
        "Struct" => "struct",
        "Interface" => "interface",
        "Enum" => "enum",
        "Delegate" => "delegate",
        _ => return None,
    };
    let links = page_links(article, &uid);
    let (namespace, assembly) = page_header(article);
    let (inherits, implements) = page_inheritance(article, &links);
    let (decl, docs, tparams, members) = page_sections(article);
    Some(Page {
        uid,
        kind,
        decl,
        docs,
        tparams,
        namespace,
        assembly,
        inherits,
        implements,
        members,
        links,
    })
}
