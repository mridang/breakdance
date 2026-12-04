//! The text of a type on a `dart doc` page, and what its links and bare names say about the types
//! the package refers to.

use super::model::Entry;
use super::site::Ctx;
use crate::base::html::Node;
use scraper::node::Node as DomNode;
use std::collections::{BTreeMap, BTreeSet};

/// What a reader found in the type text it read: the links to types, as (name, library), and the
/// identifiers that appear in a type without a link.
#[derive(Default, Clone)]
pub(crate) struct Seen {
    /// The type links found, as (type name, library that declares it).
    pub(crate) links: Vec<(String, String)>,
    /// The identifiers that appear in types without a link.
    pub(crate) unlinked: Vec<String>,
}

impl Seen {
    /// What both readings found.
    pub(crate) fn join(self, other: Seen) -> Seen {
        Seen {
            links: self.links.into_iter().chain(other.links).collect(),
            unlinked: self.unlinked.into_iter().chain(other.unlinked).collect(),
        }
    }

    /// What all the readings found.
    pub(crate) fn all(parts: impl IntoIterator<Item = Seen>) -> Seen {
        parts.into_iter().fold(Seen::default(), Seen::join)
    }

    /// The libraries each linked type name is declared in, each list sorted and without repeats.
    pub(crate) fn referenced(&self) -> BTreeMap<String, Vec<String>> {
        let pairs: Vec<(String, String)> = self
            .links
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        pairs
            .chunk_by(|a, b| a.0 == b.0)
            .map(|group| {
                let libs = group.iter().map(|(_, lib)| lib.clone()).collect();
                (group[0].0.clone(), libs)
            })
            .collect()
    }
}

/// An entry with what its reading found in the type text it read.
pub(crate) type Read = (Entry, Seen);

/// A type link on a dartdoc page: the type its `href` names and the library that declares it.
pub(crate) struct Link {
    /// The name of the type.
    pub(crate) name: String,
    /// The library that declares the type.
    pub(crate) lib: String,
}

impl Link {
    /// The kinds of declaration a `Name-kind.html` file names.
    const KINDS: [&'static str; 6] = [
        "class",
        "enum",
        "mixin",
        "extension",
        "extension-type",
        "typedef",
    ];

    /// The type an `href` names. Classes, mixins and extension types are `Name-kind.html`; enums,
    /// extensions and typedefs are a bare `Name.html`, which is a type only in a library directory
    /// (or `dart:`), never in a member's directory (`Repo/find.html`).
    pub(crate) fn parse(href: &str, libs: &BTreeMap<String, String>) -> Option<Self> {
        let path = href.split(['#', '?']).next()?;
        let segs: Vec<&str> = path.split('/').collect();
        let file = segs.last()?.strip_suffix(".html")?;
        let dir = *segs.get(segs.len().checked_sub(2)?)?;
        let external = path.starts_with("http://") || path.starts_with("https://");
        let name = match file.split_once('-') {
            Some((name, kind)) => {
                if !Self::KINDS.contains(&kind) {
                    return None;
                }
                name
            }
            None => {
                let in_lib = libs.contains_key(dir) || dir.starts_with("dart-");
                if !in_lib || (external && !dir.starts_with("dart-")) {
                    return None;
                }
                file
            }
        };
        let lib = if external {
            match dir.strip_prefix("dart-") {
                Some(core) => format!("dart:{core}"),
                None => {
                    let rest = path.split("/documentation/").nth(1)?;
                    let pkg = rest.split('/').next()?;
                    format!("package:{pkg}/{dir}.dart")
                }
            }
        } else {
            match libs.get(dir) {
                Some(own) => own.clone(),
                None => format!("package:{dir}/{dir}.dart"),
            }
        };
        Some(Self {
            name: name.to_string(),
            lib,
        })
    }
}

/// A type's element on the page: a link to a type, or the text of a type annotation.
pub(crate) struct TypeText<'a>(Node<'a>);

impl<'a> TypeText<'a> {
    /// The arrows a property's type text may start with, which the type does not include.
    const ARROWS: [char; 3] = ['\u{2190}', '\u{2192}', '\u{2194}'];
    /// The links a type's text holds, each naming the type it points at.
    const LINK: &'static str = "a";

    /// Wraps the element that holds a type.
    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// The text of the type, without its variance arrow, and what the type's links and bare names
    /// say: every link is a referenced type, and every name outside a link is unlinked.
    pub(crate) fn read(&self, cx: &Ctx) -> (String, Seen) {
        let links = self
            .0
            .all(Self::LINK)
            .into_iter()
            .filter_map(|a| a.attr("href").and_then(|h| Link::parse(h, &cx.libs)))
            .map(|link| (link.name, link.lib))
            .collect();
        let unlinked = self
            .0
            .0
            .descendants()
            .filter_map(|node| {
                let DomNode::Text(t) = node.value() else {
                    return None;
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
                (!linked && !named).then(|| identifiers(t))
            })
            .flatten()
            .collect();
        let text = self
            .0
            .text()
            .trim_start_matches(Self::ARROWS)
            .trim()
            .to_string();
        (text, Seen { links, unlinked })
    }
}

/// The identifiers a piece of type text names.
fn identifiers(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .filter(|w| !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()))
        .map(String::from)
        .collect()
}
