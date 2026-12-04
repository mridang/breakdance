//! Reads one method entry of a YARD page: its heading, visibility, docstring, tags and source
//! location.

use super::docs::{doc_text, notes};
use super::heading::source_at;
use super::helpers::{kid, sel, text_skipping};
use super::member::Member;
use super::page::VisMap;
use super::tags::tag_sections;
use crate::base::html::Source;
use crate::ruby::dump::{Access, Scope};
use scraper::ElementRef;

/// Reads a member from its detail block `d`, its heading `h3` and the heading's name `strong`.
pub(crate) fn read_member(
    d: ElementRef,
    h3: ElementRef,
    strong: ElementRef,
    vis_of: &VisMap,
) -> Member {
    let id = h3.value().attr("id").unwrap_or("").to_string();
    let member = Source::Text.read(strong);
    let stat = id.ends_with("-class_method");
    let scope = if stat { Scope::Class } else { Scope::Instance };
    let sep = if stat { "." } else { "#" };
    let attr = d
        .parent()
        .and_then(ElementRef::wrap)
        .and_then(|p| p.value().attr("id"))
        .is_some_and(|i| i.ends_with("attr_details"));
    let heading = text_skipping(h3, &["aliases", "extras", "note", "deprecated"]);
    let rest = heading
        .trim_start_matches(['#', '.'])
        .strip_prefix(member.as_str())
        .unwrap_or("")
        .to_string();
    let extras = h3
        .select(&sel("span.extras"))
        .next()
        .map(|e| Source::Text.read(e))
        .unwrap_or_default();
    let (listed_vis, listed_deprecated) = match vis_of.get(&id) {
        Some((v, dep)) => (*v, *dep),
        None => (None, false),
    };
    let mut m = Member {
        attr,
        member,
        scope,
        sep,
        rest,
        extras,
        vis: None,
        deprecated: false,
        doc: None,
        tags: vec![],
        file: None,
        line: None,
        aliases: h3
            .select(&sel(".aliases span[id]"))
            .map(|e| Source::Text.read(e))
            .collect(),
    };
    let fallback = ["private", "protected"]
        .into_iter()
        .find(|w| m.has(w))
        .and_then(Access::parse);
    m.vis = listed_vis.and_then(Access::parse).or(fallback);
    let docstring = kid(d, "docstring");
    m.doc = docstring.and_then(doc_text);
    let mut tags = kid(d, "tags").map(tag_sections).unwrap_or_default();
    if let Some(ds) = docstring {
        tags.extend(notes(ds));
    }
    m.deprecated = listed_deprecated || tags.iter().any(|t| t.tag.as_deref() == Some("deprecated"));
    let (file, line) = kid(d, "source_code").map(source_at).unwrap_or((None, None));
    m.file = file;
    m.line = line;
    m.tags = tags;
    m
}
