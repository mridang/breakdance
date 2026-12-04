//! Resolves links on a page into qualified names, so type references can be linked to their
//! symbols.

use crate::base::html::collapse_whitespace;
use scraper::{ElementRef, node::Node};
use std::collections::BTreeMap;

pub(crate) type Links = BTreeMap<String, String>;

pub(crate) fn drop_version(path: &str) -> String {
    path.split('/')
        .map(|seg| seg.split('@').next().unwrap_or(seg))
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn href_target(href: &str, own: &str) -> Option<String> {
    let href = href
        .strip_prefix("https://pkg.go.dev")
        .or_else(|| href.strip_prefix("http://pkg.go.dev"))
        .unwrap_or(href);
    let (path, frag) = href.split_once('#')?;
    if frag.is_empty() || frag.contains('.') {
        return None;
    }
    let path = path.trim_start_matches('/');
    let path = drop_version(path);
    let path = if path.is_empty() { own } else { path.as_str() };
    if path == "builtin" {
        return Some(frag.to_string());
    }
    Some(format!("{path}.{frag}"))
}

pub(crate) fn flatten(e: ElementRef, own: &str, links: &mut Links) -> String {
    let mut out = String::new();

    let (mut pkg_link, mut dot_seen): (Option<String>, bool) = (None, false);
    for n in e.children() {
        match n.value() {
            Node::Text(t) => {
                dot_seen = pkg_link.is_some() && &**t == ".";
                if !dot_seen {
                    pkg_link = None;
                }
                out.push_str(t);
            }
            Node::Element(_) => {
                let Some(c) = ElementRef::wrap(n) else {
                    continue;
                };
                let inner = flatten(c, own, links);
                let href = c.value().attr("href");
                if c.value().name() == "a"
                    && let Some(q) = href.and_then(|h| href_target(h, own))
                {
                    if dot_seen && let Some(p) = &pkg_link {
                        links.insert(format!("{p}.{}", collapse_whitespace(&inner)), q.clone());
                    }
                    links.insert(collapse_whitespace(&inner), q);
                    pkg_link = None;
                } else if c.value().name() == "a" && href.is_some_and(|h| !h.contains('#')) {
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
