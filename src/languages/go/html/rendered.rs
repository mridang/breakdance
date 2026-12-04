//! A rendered element read as text, with every link inside it resolved and recorded.

use super::links::Links;
use crate::base::html::collapse_whitespace;
use scraper::{ElementRef, node::Node};

/// An element of the page whose text and links are read.
pub struct Rendered<'a> {
    el: ElementRef<'a>,
}

impl<'a> Rendered<'a> {
    pub fn new(el: ElementRef<'a>) -> Self {
        Self { el }
    }

    /// The element's text with whitespace collapsed, recording its links in `links`.
    pub fn text(&self, own: &str, links: &mut Links) -> String {
        collapse_whitespace(&self.flatten(own, links))
    }

    /// The element's text as written, recording its links in `links`. A link to a package member
    /// is recorded under its name, and a package-qualified name such as `pkg.Name` under both.
    pub fn flatten(&self, own: &str, links: &mut Links) -> String {
        let mut out = String::new();
        let (mut pkg_link, mut dot_seen): (Option<String>, bool) = (None, false);
        for node in self.el.children() {
            match node.value() {
                Node::Text(t) => {
                    dot_seen = pkg_link.is_some() && &**t == ".";
                    if !dot_seen {
                        pkg_link = None;
                    }
                    out.push_str(t);
                }
                Node::Element(_) => {
                    let Some(child) = ElementRef::wrap(node) else {
                        continue;
                    };
                    let inner = Rendered::new(child).flatten(own, links);
                    let href = child.value().attr("href");
                    let is_link = child.value().name() == "a";
                    if is_link && let Some(q) = href.and_then(|h| Links::target(h, own)) {
                        if dot_seen && let Some(p) = &pkg_link {
                            let qualified = format!("{p}.{}", collapse_whitespace(&inner));
                            links.insert(qualified, q.clone());
                        }
                        links.insert(collapse_whitespace(&inner), q);
                        pkg_link = None;
                    } else if is_link && href.is_some_and(|h| !h.contains('#')) {
                        pkg_link = Some(collapse_whitespace(&inner));
                    } else {
                        pkg_link = None;
                    }
                    dot_seen = false;
                    out.push_str(&inner);
                }
                _ => {}
            }
        }
        out
    }
}
