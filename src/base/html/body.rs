//! The heading, docstring and base-class queries of an object: its signature and labels, its body,
//! and the base classes it lists.

use super::query::{Queries, direct_child};
use super::source::Source;
use super::text::has_class;
use scraper::ElementRef;

impl Queries {
    pub fn signature_of(&self, el: &ElementRef<'_>) -> String {
        direct_child(el, &self.heading)
            .and_then(|h| {
                h.select(&self.signature)
                    .next()
                    .map(|e| Source::Text.read(e))
            })
            .unwrap_or_default()
    }

    pub fn labels_of(&self, el: &ElementRef<'_>) -> Vec<String> {
        direct_child(el, &self.heading)
            .map(|h| {
                h.select(&self.labels)
                    .map(|e| Source::Text.read(e))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The body of an object, the element of the layout's contents class.
    fn body<'a>(&self, el: &ElementRef<'a>) -> Option<ElementRef<'a>> {
        el.children()
            .filter_map(ElementRef::wrap)
            .find(|c| has_class(c, self.layout.contents))
    }

    /// The body's paragraphs and lists as text, skipping nested objects and the docs-skip children.
    pub fn docs_of(&self, el: &ElementRef<'_>) -> Option<String> {
        let parts: Vec<String> = self
            .body(el)?
            .children()
            .filter_map(ElementRef::wrap)
            .filter(|c| !self.is_object(c) && !self.docs_skip.matches(c))
            .map(|e| Source::Text.read(e))
            .filter(|t| !t.is_empty())
            .collect();
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }

    /// The base-class text inside the object whose nearest enclosing object is the object itself.
    pub fn bases_of(&self, el: &ElementRef<'_>) -> Vec<String> {
        el.select(&self.bases)
            .filter(|code| self.nearest_object(code).is_some_and(|o| o.id() == el.id()))
            .map(|e| Source::Text.read(e))
            .collect()
    }

    fn nearest_object<'a>(&self, el: &ElementRef<'a>) -> Option<ElementRef<'a>> {
        el.ancestors()
            .filter_map(ElementRef::wrap)
            .find(|a| self.is_object(a))
    }
}

#[cfg(test)]
#[path = "body.test.rs"]
mod tests;
