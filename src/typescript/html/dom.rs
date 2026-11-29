//! Small DOM helpers over scraper elements: selectors, child lookup, class checks and text.

use super::*;

pub(crate) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

pub(crate) fn all<'a>(e: ElementRef<'a>, s: &str) -> Vec<ElementRef<'a>> {
    let selector = sel(s);
    e.select(&selector).collect()
}

pub(crate) fn one<'a>(e: ElementRef<'a>, s: &str) -> Option<ElementRef<'a>> {
    all(e, s).into_iter().next()
}

pub(crate) fn children<'a>(e: ElementRef<'a>, name: &str) -> Vec<ElementRef<'a>> {
    e.children()
        .filter_map(ElementRef::wrap)
        .filter(|c| c.value().name() == name)
        .collect()
}

pub(crate) fn first_child<'a>(
    e: ElementRef<'a>,
    name: &str,
    class: Option<&str>,
) -> Option<ElementRef<'a>> {
    e.children()
        .filter_map(ElementRef::wrap)
        .find(|c| c.value().name() == name && class.is_none_or(|k| has_class(c, k)))
}

pub(crate) fn has_class(e: &ElementRef, class: &str) -> bool {
    e.value().classes().any(|c| c == class)
}

pub(crate) fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn text_of(e: ElementRef) -> String {
    collapse(&e.text().collect::<String>())
}

/// Text of `e` without the text of its child elements named in `skip`.
pub(crate) fn own_text(e: ElementRef, skip: &[&str]) -> String {
    let mut out = String::new();
    for child in e.children() {
        if let Some(t) = child.value().as_text() {
            out.push_str(t);
        } else if let Some(c) = ElementRef::wrap(child)
            && !skip.contains(&c.value().name())
        {
            out.push_str(&c.text().collect::<String>());
        }
    }
    collapse(&out)
}

/// Text of the `code.tsd-tag` labels directly inside `e` (`Optional`, `Static`, `Internal`...).
pub(crate) fn tag_texts(e: ElementRef) -> Vec<String> {
    children(e, "code")
        .into_iter()
        .filter(|c| has_class(c, "tsd-tag"))
        .map(text_of)
        .collect()
}
