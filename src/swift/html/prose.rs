//! The prose and the supertype lists of a rendered page.

use super::dom::{sel, url_key};
use super::sig::Supertype;
use crate::base::html::Source;
use scraper::ElementRef;

/// The abstract and the body paragraphs of a page, joined one per line. Paragraphs inside a list or
/// an aside are left out, and empty ones are dropped.
pub(super) fn docs(doc: ElementRef) -> String {
    let mut docs: Vec<String> = doc
        .select(&sel(".abstract"))
        .next()
        .map(|e| Source::Text.read(e))
        .into_iter()
        .collect();
    for p in doc.select(&sel(".primary-content .content p")) {
        let inside_list = p
            .ancestors()
            .filter_map(ElementRef::wrap)
            .any(|a| matches!(a.value().name(), "dl" | "aside"));
        if !inside_list {
            docs.push(Source::Text.read(p));
        }
    }
    docs.iter()
        .filter(|d| !d.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `Conforms To` and `Inherits From` entries: the relationship kind, the link to the page they
/// name when one is in the input, and the text as shown.
pub(super) fn supers(doc: ElementRef) -> Vec<(Supertype, String)> {
    let mut supers = Vec::new();
    for section in doc.select(&sel(".contenttable-section")) {
        let Some(title) = section.select(&sel("h3.contenttable-title")).next() else {
            continue;
        };
        let rel = match Source::Text.read(title).as_str() {
            "Conforms To" => "conformsTo",
            "Inherits From" => "inheritsFrom",
            _ => continue,
        };
        for item in section.select(&sel("li.relationships-item")) {
            let link = item
                .select(&sel("a"))
                .next()
                .and_then(|a| a.value().attr("href"))
                .and_then(url_key);
            supers.push((Supertype { kind: rel, link }, Source::Text.read(item)));
        }
    }
    supers
}
