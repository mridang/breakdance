//! Reads an object's dotted path, its rendered docstring and its base classes from its page node.

use super::*;

/// The dotted path of an object: the anchor before a module's heading, else the heading id.
pub(super) fn object_path(el: &ElementRef, kind: &str) -> Option<String> {
    if kind == "module"
        && let Some(a) = el
            .children()
            .filter_map(ElementRef::wrap)
            .find(|c| c.value().name() == "a" && c.value().attr("id").is_some())
    {
        return a.value().attr("id").map(String::from);
    }
    heading(el)?.value().attr("id").map(String::from)
}
/// Rendered docstring text: the paragraphs and lists of the object, without its tables,
/// section titles, base line or nested objects.
pub(super) fn docs_of(el: &ElementRef) -> Option<String> {
    let c = contents(el)?;
    let mut parts = vec![];
    for child in c.children().filter_map(ElementRef::wrap) {
        if is_object(&child)
            || has_class(&child, "doc-children")
            || has_class(&child, "doc-class-bases")
            || child.value().name() == "table"
            || child.select(&sel(".doc-section-title")).next().is_some()
        {
            continue;
        }
        let t = Source::Text.read(child);
        if !t.is_empty() {
            parts.push(t);
        }
    }
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}
/// The base classes as the page writes them (aliases are already resolved by the renderer).
pub(super) fn bases_of(el: &ElementRef) -> Vec<String> {
    let Some(c) = contents(el) else {
        return vec![];
    };
    c.children()
        .filter_map(ElementRef::wrap)
        .filter(|p| has_class(p, "doc-class-bases"))
        .flat_map(|p| {
            p.select(&sel("code"))
                .map(|e| Source::Text.read(e))
                .collect::<Vec<_>>()
        })
        .collect()
}
