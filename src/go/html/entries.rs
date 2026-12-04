//! Reads one page heading together with the declaration and documentation that follow it.

use super::dialect::GoSig;
use super::following::following;
use super::links::Links;
use crate::base::html::{Entry, Source};
use scraper::ElementRef;

/// Reads a heading element and gathers the blocks that follow it into one entry. The entry's path
/// is the heading id; a data-kind that is not function, method or type becomes `unknown`, with the
/// original kept on the signature.
pub fn read_heading(element: ElementRef<'_>, own: &str) -> Entry<GoSig> {
    let mut links = Links::new();
    let (decl, docs, extra) = following(element, own, &mut links);
    let data_kind = Source::Attr("data-kind").read(element);
    let kind = match data_kind.as_str() {
        "function" => "function",
        "method" => "method",
        "type" => "type",
        _ => "unknown",
    };
    let sig = GoSig {
        data_kind,
        decl,
        extra,
        links,
    };
    let mut entry = Entry::new(kind, Source::Attr("id").read(element), vec![], sig);
    entry.docs = Some(docs);
    entry
}
