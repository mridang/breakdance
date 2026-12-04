//! Reads the tag sections of a YARD page: parameters, returns, raises, see-also and examples.

use super::helpers::{kid, kids, sel};
use crate::base::html::{Source, has_class};
use crate::ruby::dump::Tag;
use scraper::ElementRef;

/// One item of a tag list: its name, its types (one `<tt>` each) and its description.
pub(crate) fn tag_item(tag: &str, li: ElementRef) -> Tag {
    let types: Vec<String> = li
        .select(&sel(".type tt"))
        .map(|e| Source::Text.read(e))
        .collect();
    let desc = if tag == "see" {
        Some(Source::Text.read(li))
    } else {
        kid(li, "inline").map(|e| Source::Text.read(e))
    };
    Tag {
        tag: Some(tag.into()),
        name: kid(li, "name").map(|e| Source::Text.read(e)),
        types: (!types.is_empty()).then_some(types),
        text: desc.filter(|s| !s.is_empty()),
    }
}

/// The tag sections of a `div.tags`: parameters, returns, raises, see-also and examples.
pub(crate) fn tag_sections(section: ElementRef) -> Vec<Tag> {
    let mut out = vec![];
    for c in kids(section) {
        if has_class(&c, "examples") {
            out.extend(c.select(&sel("pre")).map(|pre| Tag {
                tag: Some("example".into()),
                text: Some(pre.text().collect::<String>().trim().to_string()),
                ..Default::default()
            }));
            continue;
        }
        let tag = ["param", "return", "raise", "see"]
            .into_iter()
            .find(|t| has_class(&c, t));
        if let (Some(tag), "ul") = (tag, c.value().name()) {
            out.extend(kids(c).into_iter().map(|li| tag_item(tag, li)));
        }
    }
    out
}
