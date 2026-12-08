//! The reads of the blocks a Go docs page puts after a heading or a value declaration: a paragraph's
//! text, a declaration's text, and the links of either, resolved to the qualified names they point
//! at. Every generator's reader uses them, so they are shared at the language level.

use crate::base::html::{Child, Node};

/// The reads of the blocks after a heading or a value declaration.
pub(crate) struct Block;

impl Block {
    /// The text of a paragraph; other blocks have none.
    pub(crate) fn paragraph(block: Node<'_>) -> Option<String> {
        (block.tag() == "p").then(|| block.text())
    }

    /// The declaration a block holds, as written: a `pre`, or the first `pre` of a wrapper.
    pub(crate) fn code(block: Node<'_>) -> Option<String> {
        Self::declaration(block).map(Node::raw_text)
    }

    /// The `pre` a declaration block is, or holds.
    fn declaration(block: Node<'_>) -> Option<Node<'_>> {
        match block.tag() {
            "pre" => Some(block),
            "div" => block.first("pre"),
            _ => None,
        }
    }

    /// The links of a paragraph or a declaration, each as its text and href joined by a space.
    pub(crate) fn links(block: Node<'_>) -> Vec<String> {
        match block.tag() {
            "p" => Self::pairs(block),
            _ => Self::declaration(block)
                .map(Self::pairs)
                .unwrap_or_default(),
        }
    }

    /// The links under an element, inner links first. A link to a name is kept under its text,
    /// and a package link, `.` and a link, as in `dep.Headers`, under the joined text too. A text
    /// with whitespace names no type, so it is left out.
    fn pairs(element: Node<'_>) -> Vec<String> {
        let children = element.nodes();
        let pairs = children
            .iter()
            .enumerate()
            .flat_map(|(at, child)| match child {
                Child::Element(el) => {
                    let own = Self::pairs(*el).into_iter();
                    own.chain(Self::link(*el, &children[..at])).collect()
                }
                Child::Text(_) => vec![],
            });
        pairs.collect()
    }

    /// The pairs one link gives, given the children before it.
    fn link(a: Node<'_>, before: &[Child<'_>]) -> Vec<String> {
        let href = a
            .attr("href")
            .filter(|h| a.tag() == "a" && Self::target(h, "").is_some());
        let Some(href) = href else {
            return vec![];
        };
        let text = a.text();
        let package = match before {
            [.., Child::Element(p), Child::Text(".")]
                if p.tag() == "a" && p.attr("href").is_some_and(|h| !h.contains('#')) =>
            {
                Some(format!("{}.{text}", p.text()))
            }
            _ => None,
        };
        let names = package.into_iter().chain([text]);
        let names = names.filter(|name| !name.is_empty() && !name.contains(char::is_whitespace));
        names.map(|name| format!("{name} {href}")).collect()
    }

    /// The qualified name an href points at from the package `own`, or none when it names no
    /// symbol. A builtin name stays bare, and a version in the path is dropped.
    pub(crate) fn target(href: &str, own: &str) -> Option<String> {
        let site = ["https://pkg.go.dev", "http://pkg.go.dev"];
        let href = site
            .iter()
            .find_map(|s| href.strip_prefix(s))
            .unwrap_or(href);
        let (path, name) = href.split_once('#')?;
        if name.is_empty() || name.contains('.') {
            return None;
        }
        let segments = path.trim_matches('/').split('/');
        let path: Vec<&str> = segments.map(|s| s.split('@').next().unwrap_or(s)).collect();
        let path = match path.join("/") {
            path if path.is_empty() => own.to_string(),
            path => path,
        };
        Some(match path.as_str() {
            "builtin" => name.to_string(),
            _ => format!("{path}.{name}"),
        })
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "blocks.test.rs"]
mod tests;
