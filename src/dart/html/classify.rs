//! Works out what a `dart doc` page is from its heading and its description.

use super::super::json::norm;
use super::dom::sel;
use super::page::{Page, declaration_word, member_page, strip_generics};
use crate::base::html::Source;
use scraper::ElementRef;

/// What a page is: the library, a declaration with its kind, a member's own page, or a typedef. A
/// page with no main content, or a heading of no known kind, is `None`.
pub(super) fn classify(doc: ElementRef) -> Option<Page> {
    let main = doc.select(&sel("#dartdoc-main-content")).next()?;
    let dir = main
        .value()
        .attr("data-below-sidebar")
        .and_then(|a| a.split('/').next())
        .unwrap_or("")
        .to_string();
    let h1 = main.select(&sel("h1")).next()?;
    let span = h1.select(&sel("span")).next()?;
    let class = span.value().attr("class").unwrap_or("");
    let kind = class
        .split_whitespace()
        .find_map(|c| c.strip_prefix("kind-"))?;
    let raw_span: String = span.text().collect();
    let raw_h1: String = h1.text().collect();
    let after = raw_h1
        .split_once(raw_span.as_str())
        .map(|(_, a)| a)
        .unwrap_or("");
    let heading = strip_generics(&raw_span);
    if kind == "library" {
        let entry = doc
            .select(&sel(".self-crumb"))
            .next()
            .map(|e| Source::Text.read(e))
            .filter(|e| e.ends_with(".dart"));
        return Some(Page::Library {
            name: heading,
            dir,
            entry,
        });
    }
    let desc = doc
        .select(&sel("meta[name=description]"))
        .next()
        .and_then(|m| m.value().attr("content"))
        .unwrap_or("");
    let library = desc
        .split(" from the ")
        .nth(1)
        .and_then(|r| r.split(" library").next())
        .unwrap_or(&dir)
        .to_string();
    let is_decl = matches!(
        kind,
        "class" | "enum" | "mixin" | "extension" | "extension-type" | "typedef"
    );
    if is_decl {
        let word = norm(after);
        return match declaration_word(&word).unwrap_or(kind) {
            "typedef" => Some(Page::Typedef),
            k => Some(Page::Decl {
                kind: k.to_string(),
                name: heading,
                library,
                dir,
            }),
        };
    }
    Some(member_page(main, desc, &library, &raw_span))
}
