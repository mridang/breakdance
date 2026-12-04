//! The element wrapper for pkg.go.dev pages: an element read as text, with every link inside it
//! resolved to the qualified name it points at. The links come back with the text, in document
//! order, so the caller decides what to keep.

use crate::base::html::collapse_whitespace;
use scraper::{ElementRef, node::Node};
use std::collections::BTreeMap;

/// The link texts of one object, each mapped to the qualified name it points at.
#[derive(Clone, Default)]
pub struct Links(BTreeMap<String, String>);

impl Links {
    /// Links built from pairs of link text and qualified name. A later pair replaces an earlier one
    /// with the same text.
    pub fn of(pairs: Vec<(String, String)>) -> Self {
        Self(pairs.into_iter().collect())
    }

    /// The qualified name a link text resolves to, if the text was seen as a link.
    pub fn get(&self, text: &str) -> Option<&String> {
        self.0.get(text)
    }

    /// The qualified name an `href` points at, relative to the package `own`, or none when the href
    /// names a fragment that is not a symbol.
    pub fn target(href: &str, own: &str) -> Option<String> {
        let href = href
            .strip_prefix("https://pkg.go.dev")
            .or_else(|| href.strip_prefix("http://pkg.go.dev"))
            .unwrap_or(href);
        let (path, frag) = href.split_once('#')?;
        if frag.is_empty() || frag.contains('.') {
            return None;
        }
        let path = Self::drop_version(path.trim_start_matches('/'));
        let path = if path.is_empty() {
            own.to_string()
        } else {
            path
        };
        if path == "builtin" {
            return Some(frag.to_string());
        }
        Some(format!("{path}.{frag}"))
    }

    /// The path with every `@version` suffix removed from its segments.
    fn drop_version(path: &str) -> String {
        path.split('/')
            .map(|seg| seg.split('@').next().unwrap_or(seg))
            .collect::<Vec<_>>()
            .join("/")
    }
}

/// The text of one element as written, and the links inside it.
pub struct Rendered {
    /// The text, with its whitespace as written or collapsed by the reader that made it.
    pub text: String,
    /// Each link text paired with the qualified name it points at, in document order.
    pub links: Vec<(String, String)>,
}

/// The state of a walk over one element's children.
#[derive(Default)]
struct Walk {
    /// The text read so far.
    out: String,
    /// The links read so far, in order.
    links: Vec<(String, String)>,
    /// The package-qualifier link that the next `.` text would extend, if the last node was one.
    pkg_link: Option<String>,
    /// Whether the last node was a `.` text right after a package-qualifier link.
    dot_seen: bool,
}

/// An element's text as written, with its links. A link to a package member is recorded under its
/// name, and a package-qualified name such as `pkg.Name` under both.
pub fn flatten(el: ElementRef<'_>, own: &str) -> Rendered {
    let walk = el
        .children()
        .fold(Walk::default(), |walk, node| match node.value() {
            Node::Text(t) => text_step(walk, &**t),
            Node::Element(_) => match ElementRef::wrap(node) {
                Some(child) => element_step(walk, child, own),
                None => walk,
            },
            _ => walk,
        });
    Rendered {
        text: walk.out,
        links: walk.links,
    }
}

/// The element's text with whitespace collapsed, and its links.
pub fn collapsed(el: ElementRef<'_>, own: &str) -> Rendered {
    let read = flatten(el, own);
    Rendered {
        text: collapse_whitespace(&read.text),
        links: read.links,
    }
}

/// Reads one text node: a `.` directly after a package-qualifier link keeps that link pending.
fn text_step(walk: Walk, text: &str) -> Walk {
    let dot = text == ".";
    Walk {
        dot_seen: walk.pkg_link.is_some() && dot,
        pkg_link: walk.pkg_link.filter(|_| dot),
        out: walk.out + text,
        ..walk
    }
}

/// Reads one element child: its own text and links, then the link it is, if it is one.
fn element_step(walk: Walk, child: ElementRef<'_>, own: &str) -> Walk {
    let inner = flatten(child, own);
    let is_link = child.value().name() == "a";
    let href = child.value().attr("href");
    let target = if is_link {
        href.and_then(|h| Links::target(h, own))
    } else {
        None
    };
    let text = collapse_whitespace(&inner.text);
    let new_links: Vec<(String, String)> = match &target {
        Some(q) => walk
            .dot_seen
            .then_some(())
            .and(walk.pkg_link.as_ref())
            .map(|p| (format!("{p}.{text}"), q.clone()))
            .into_iter()
            .chain([(text.clone(), q.clone())])
            .collect(),
        None => vec![],
    };
    let pkg_link = if target.is_some() {
        None
    } else if is_link && href.is_some_and(|h| !h.contains('#')) {
        Some(text)
    } else {
        None
    };
    Walk {
        out: walk.out + &inner.text,
        links: walk
            .links
            .into_iter()
            .chain(inner.links)
            .chain(new_links)
            .collect(),
        pkg_link,
        dot_seen: false,
    }
}
