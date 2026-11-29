//! Finds the object nodes of a rendered mkdocstrings page and reads their headings and contents.

use super::*;

pub(super) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}
pub(super) fn has_class(e: &ElementRef, c: &str) -> bool {
    e.value()
        .attr("class")
        .is_some_and(|v| v.split_whitespace().any(|x| x == c))
}
pub(super) fn text_of(e: ElementRef) -> String {
    e.text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub(super) fn is_object(e: &ElementRef) -> bool {
    has_class(e, "doc-object")
}
/// The object kind of a `div.doc-object`, or `None` for objects the adapter does not read.
pub(super) fn kind_of_object(e: &ElementRef) -> Option<&'static str> {
    [
        ("doc-module", "module"),
        ("doc-class", "class"),
        ("doc-function", "function"),
        ("doc-attribute", "attribute"),
    ]
    .into_iter()
    .find(|(c, _)| has_class(e, c))
    .map(|(_, k)| k)
}
/// Objects under `el` that are not inside another object, in document order.
pub(super) fn child_objects<'a>(el: ElementRef<'a>, out: &mut Vec<ElementRef<'a>>) {
    for child in el.children() {
        if let Some(c) = ElementRef::wrap(child) {
            if is_object(&c) {
                out.push(c);
            } else {
                child_objects(c, out);
            }
        }
    }
}
pub(super) fn heading<'a>(el: &ElementRef<'a>) -> Option<ElementRef<'a>> {
    el.children()
        .filter_map(ElementRef::wrap)
        .find(|c| matches!(c.value().name(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6"))
}
pub(super) fn contents<'a>(el: &ElementRef<'a>) -> Option<ElementRef<'a>> {
    el.children()
        .filter_map(ElementRef::wrap)
        .find(|c| has_class(c, "doc-contents"))
}
