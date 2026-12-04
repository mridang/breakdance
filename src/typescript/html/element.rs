//! A rendered element of a TypeDoc page, with the queries the page objects run on it.

use crate::base::html::collapse_whitespace;
use scraper::{ElementRef, Selector};

/// The page objects' view of one element: CSS queries, child lookups, class checks and text.
#[derive(Clone, Copy)]
pub(crate) struct Element<'a>(ElementRef<'a>);

impl<'a> Element<'a> {
    /// Containers whose content is a member, not the page itself.
    const MEMBER_SCOPES: &'static [&'static str] = &[
        "tsd-member",
        "tsd-member-group",
        "tsd-description",
        "tsd-signatures",
        "tsd-index-group",
        "tsd-hierarchy",
    ];

    pub(crate) fn new(element: ElementRef<'a>) -> Self {
        Self(element)
    }

    /// The scraper element this wraps.
    pub(crate) fn node(self) -> ElementRef<'a> {
        self.0
    }

    /// Every descendant matching the CSS selector, in document order.
    pub(crate) fn select(self, css: &str) -> Vec<Element<'a>> {
        let selector = Selector::parse(css).expect("static selector");
        self.0.select(&selector).map(Element::new).collect()
    }

    /// The first descendant matching the CSS selector.
    pub(crate) fn one(self, css: &str) -> Option<Element<'a>> {
        self.select(css).into_iter().next()
    }

    /// The direct child elements, in order.
    pub(crate) fn children(self) -> Vec<Element<'a>> {
        self.0
            .children()
            .filter_map(ElementRef::wrap)
            .map(Element::new)
            .collect()
    }

    /// The direct child elements called `name`.
    pub(crate) fn children_named(self, name: &str) -> Vec<Element<'a>> {
        self.children()
            .into_iter()
            .filter(|c| c.0.value().name() == name)
            .collect()
    }

    /// The first direct child called `name`, carrying `class` when one is given.
    pub(crate) fn child(self, name: &str, class: Option<&str>) -> Option<Element<'a>> {
        self.children()
            .into_iter()
            .find(|c| c.0.value().name() == name && class.is_none_or(|k| c.has_class(k)))
    }

    /// Whether the element's class attribute names `class`.
    pub(crate) fn has_class(self, class: &str) -> bool {
        self.0.value().classes().any(|c| c == class)
    }

    /// The element's text, whitespace collapsed.
    pub(crate) fn text(self) -> String {
        collapse_whitespace(&self.0.text().collect::<String>())
    }

    /// The text without the text of the children named in `skip`, whitespace collapsed.
    pub(crate) fn own_text(self, skip: &[&str]) -> String {
        let mut out = String::new();
        for child in self.0.children() {
            if let Some(t) = child.value().as_text() {
                out.push_str(t);
            } else if let Some(c) = ElementRef::wrap(child)
                && !skip.contains(&c.value().name())
            {
                out.push_str(&c.text().collect::<String>());
            }
        }
        collapse_whitespace(&out)
    }

    /// Whether the element sits inside a member container rather than the page itself.
    pub(crate) fn in_member(self) -> bool {
        self.0.ancestors().filter_map(ElementRef::wrap).any(|a| {
            Self::MEMBER_SCOPES
                .iter()
                .any(|c| Element::new(a).has_class(c))
        })
    }
}
