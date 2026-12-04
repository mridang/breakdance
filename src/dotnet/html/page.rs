//! Reads DocFX type pages through the shared dialect trait.

use super::header::{page_header, page_inheritance};
use super::links::page_links;
use super::sections::page_sections;
use super::text::first;
use super::types::{Item, Sig};
use crate::base::html::{Dialect, Entry, Page, Source};
use anyhow::Result;

/// The DocFX dialect: one entry per type page, members nested in it.
pub(crate) struct Docfx;

impl Dialect for Docfx {
    type Sig = Sig;

    /// Reads one type page; namespace, toc and index pages have no objects.
    fn objects(&self, page: &Page) -> Result<Vec<Item>> {
        Ok(type_entry(page).into_iter().collect())
    }
}

fn type_entry(doc: &Page) -> Option<Item> {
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
    let sig = Sig {
        uid: Some(uid.clone()),
        decl,
        tparams,
        namespace,
        assembly,
        implements,
        links,
    };
    let mut e = Entry::new(kind, uid, vec![], sig);
    e.bases = inherits;
    e.docs = Some(docs);
    e.members = members;
    Some(e)
}
