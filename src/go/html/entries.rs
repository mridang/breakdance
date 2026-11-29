//! Reads one page heading together with the declaration and documentation that follow it.

use super::following::following;
use super::links::Links;
use crate::base::html::Source;
use scraper::ElementRef;

/// One heading on a page with its identifier, kind, declaration, documentation and extra blocks.
pub struct Heading {
    pub id: String,
    pub kind: String,
    pub decl: Option<String>,
    pub docs: String,
    pub extra: Vec<String>,
    pub links: Links,
}

/// Reads a heading element and gathers the blocks that follow it into one record.
pub fn read_heading(element: ElementRef<'_>, own: &str) -> Heading {
    let mut links = Links::new();
    let (decl, docs, extra) = following(element, own, &mut links);
    Heading {
        id: Source::Attr("id").read(element),
        kind: Source::Attr("data-kind").read(element),
        decl,
        docs,
        extra,
        links,
    }
}
