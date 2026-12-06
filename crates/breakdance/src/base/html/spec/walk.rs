//! The text under an element, read with some elements dropped and links optionally named.

use crate::base::html::{Links, Node};
use scraper::{ElementRef, Selector};

/// Reads the text under an element. Elements matching a skip selector are dropped with their text,
/// and when links are given each `a` element is replaced by the name the links give it.
pub struct Walk<'a> {
    /// The parsed selectors of the elements dropped together with their text.
    skip: Vec<Selector>,
    /// Names each link, or none when links are shown as written.
    links: Option<&'a dyn Links>,
}

impl<'a> Walk<'a> {
    /// A walk that drops the elements the CSS selectors in `skip` match.
    pub fn new(skip: &[&str], links: Option<&'a dyn Links>) -> Self {
        let skip = skip
            .iter()
            .map(|css| Selector::parse(css).expect("static selector"))
            .collect();
        Self { skip, links }
    }

    /// The text under the element, in document order, with the markup's whitespace kept as written.
    pub fn text(&self, el: ElementRef<'_>) -> String {
        el.children()
            .map(|child| match ElementRef::wrap(child) {
                Some(inner) => self.element(inner),
                None => child
                    .value()
                    .as_text()
                    .map(|text| text.to_string())
                    .unwrap_or_default(),
            })
            .collect()
    }

    /// The text one element contributes: nothing when it is skipped, its name when it is a named
    /// link, and its own text otherwise.
    fn element(&self, el: ElementRef<'_>) -> String {
        if self.skip.iter().any(|selector| selector.matches(&el)) {
            return String::new();
        }
        self.name_of(el).unwrap_or_else(|| self.text(el))
    }

    /// The name the links give an `a` element, or none when there are no links or no name.
    fn name_of(&self, el: ElementRef<'_>) -> Option<String> {
        let links = self.links?;
        let node = Node(el);
        match node.tag() {
            "a" => links.name(node),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "walk.test.rs"]
mod tests;
