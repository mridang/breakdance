//! Reads doc comments, tags, deprecation, source location and visibility of TypeDoc HTML pages.

use super::*;

pub(crate) fn in_member(e: &ElementRef) -> bool {
    e.ancestors()
        .filter_map(ElementRef::wrap)
        .any(|a| MEMBER_SCOPES.iter().any(|c| has_class(&a, c)))
}

/// The page's own doc comment blocks (not a member's).
pub(crate) fn page_comments(root: ElementRef) -> Vec<ElementRef> {
    all(root, "div.col-content div.tsd-comment.tsd-typography")
        .into_iter()
        .filter(|c| !in_member(c))
        .collect()
}

/// Direct `div.tsd-comment` blocks of a container. TypeDoc puts `@deprecated` in a block of its
/// own, after the Returns heading, so every block is read.
pub(crate) fn comment_blocks(container: ElementRef) -> Vec<ElementRef> {
    children(container, "div")
        .into_iter()
        .filter(|c| has_class(c, "tsd-comment"))
        .collect()
}

pub(crate) fn page_aside(root: ElementRef) -> Option<ElementRef> {
    all(root, "div.col-content aside.tsd-sources")
        .into_iter()
        .find(|c| !in_member(c))
}

/// The modifier tag (`@internal`, `@beta`, `@alpha`) a TypeDoc label stands for.
pub(crate) fn modifier_annotation(label: &str) -> Option<&'static str> {
    match label {
        "Internal" => Some("@internal"),
        "Alpha" => Some("@alpha"),
        "Beta" => Some("@beta"),
        _ => None,
    }
}

/// Reads doc comment blocks. `labels` are the modifier labels printed with the declaration
/// (`Internal`, `Beta`...): next to a member's description, or in a page title.
pub(crate) fn read_doc(comments: &[ElementRef], labels: &[String]) -> HtmlDoc {
    let mut doc = HtmlDoc::default();
    let mut parts = vec![];
    for c in comments {
        for child in c.children().filter_map(ElementRef::wrap) {
            if has_class(&child, "tsd-tag-deprecated") {
                doc.deprecated = Some(Deprecation {
                    message: one(child, "p")
                        .map(|e| Source::Text.read(e))
                        .filter(|m| !m.is_empty()),
                    since: None,
                    for_removal: false,
                });
            } else if !child.value().classes().any(|k| k.starts_with("tsd-tag")) {
                let t = Source::Text.read(child);
                if !t.is_empty() {
                    parts.push(t);
                }
            }
        }
    }
    if !parts.is_empty() {
        doc.docs = Some(parts.join("\n\n"));
    }
    doc.annotations = labels
        .iter()
        .filter_map(|l| modifier_annotation(l))
        .map(str::to_string)
        .collect();
    doc.internal = doc.annotations.iter().any(|a| a == "@internal");
    doc
}

pub(crate) fn apply_doc(s: &mut Symbol, d: &HtmlDoc) {
    s.docs = d.docs.clone();
    s.deprecated = d.deprecated.clone();
    s.internal = d.internal;
    for a in &d.annotations {
        if !s.annotations.contains(a) {
            s.annotations.push(a.clone());
        }
    }
}
