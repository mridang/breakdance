//! The text of a type on a dartdoc page, and what its links and bare names say about the types the
//! package refers to.

use super::context::Context;
use super::link::Link;
use super::node::Node;
use scraper::node::Node as DomNode;

/// A type's element on the page: a link to a type, or the text of a type annotation.
pub(crate) struct TypeText<'a>(Node<'a>);

impl<'a> TypeText<'a> {
    /// Wraps the element that holds a type.
    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// The text of the type, without its variance arrow. Records every link the type makes as a
    /// referenced type, and every name it leaves unlinked.
    pub(crate) fn read(&self, cx: &mut Context) -> String {
        for a in self.0.select("a") {
            if let Some(link) = a.attr("href").and_then(|h| Link::parse(h, cx)) {
                cx.record_link(link.name, link.lib);
            }
        }
        for node in self.0.element().descendants() {
            let DomNode::Text(t) = node.value() else {
                continue;
            };
            let named = node.ancestors().any(|x| {
                x.value().as_element().is_some_and(|el| {
                    el.attr("class")
                        .is_some_and(|c| c.contains("parameter-name"))
                })
            });
            let linked = node
                .ancestors()
                .any(|x| x.value().as_element().is_some_and(|el| el.name() == "a"));
            if !linked && !named {
                cx.record_unlinked(identifiers(t));
            }
        }
        self.0
            .read()
            .trim_start_matches(['\u{2190}', '\u{2192}', '\u{2194}'])
            .trim()
            .to_string()
    }
}

/// The identifiers a piece of type text names.
fn identifiers(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .filter(|w| !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()))
        .map(String::from)
        .collect()
}
