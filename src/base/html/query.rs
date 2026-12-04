//! Element queries the reader runs against a rendered page, with the layout's selectors parsed
//! once.

use super::layout::Layout;
use anyhow::{Result, anyhow};
use scraper::{ElementRef, Selector};

/// A layout with its selectors parsed, ready to answer the reader's questions about a page.
pub struct Queries {
    pub layout: Layout,
    pub(super) object: Selector,
    pub(super) anchors: Vec<(&'static str, Selector)>,
    pub(super) heading: Selector,
    pub(super) signature: Selector,
    pub(super) labels: Selector,
    pub(super) docs_skip: Selector,
    pub(super) bases: Selector,
}

fn parse(css: &str) -> Result<Selector> {
    Selector::parse(css).map_err(|e| anyhow!("invalid selector {css}: {e:?}"))
}

/// The first direct child of `el` that matches the selector.
pub(super) fn direct_child<'a>(el: &ElementRef<'a>, sel: &Selector) -> Option<ElementRef<'a>> {
    el.children()
        .filter_map(ElementRef::wrap)
        .find(|c| sel.matches(c))
}

impl Queries {
    /// Parses every selector of the layout; an invalid selector is an error.
    pub fn new(layout: Layout) -> Result<Self> {
        let anchors = layout
            .anchors
            .iter()
            .map(|&(kind, css)| -> Result<_> { Ok((kind, parse(css)?)) })
            .collect::<Result<_>>()?;
        Ok(Self {
            layout,
            object: parse(layout.object)?,
            anchors,
            heading: parse(layout.heading)?,
            signature: parse(layout.signature)?,
            labels: parse(layout.labels)?,
            docs_skip: parse(layout.docs_skip)?,
            bases: parse(layout.bases)?,
        })
    }

    pub fn is_object(&self, el: &ElementRef<'_>) -> bool {
        self.object.matches(el)
    }

    pub fn kind_of(&self, el: &ElementRef<'_>) -> Option<&'static str> {
        self.layout.kind_of(el)
    }

    /// Objects under `el` that are not inside another object, in document order.
    pub fn child_objects<'a>(&self, el: ElementRef<'a>) -> Vec<ElementRef<'a>> {
        el.children()
            .filter_map(ElementRef::wrap)
            .flat_map(|child| {
                if self.is_object(&child) {
                    vec![child]
                } else {
                    self.child_objects(child)
                }
            })
            .collect()
    }

    /// The object's path: the id of its anchor child for its kind, else the id of its heading.
    pub fn path_of(&self, el: &ElementRef<'_>, kind: &str) -> Option<String> {
        let anchor = self
            .anchors
            .iter()
            .find(|(k, _)| *k == kind)
            .and_then(|(_, sel)| direct_child(el, sel));
        anchor
            .or_else(|| direct_child(el, &self.heading))?
            .value()
            .attr("id")
            .map(String::from)
    }
}

#[cfg(test)]
#[path = "query.test.rs"]
mod tests;
