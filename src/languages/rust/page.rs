//! The page level of a rustdoc file: its head (kind, module path, item name and rustdoc version),
//! the links the page holds, and the dispatch that reads the page as a module, an item, or as the
//! bare entry of a page that is neither.

use super::item_page::ItemPage;
use super::model::{ItemKind, RustSig};
use super::module_page::ModulePage;
use super::read::{Skip, in_member};
use crate::base::html::{Entry, Node, Page as Doc, collapse_whitespace};
use crate::model::Origin;
use std::collections::HashMap;

/// Reads one rendered page into its entries. Pages that are not rustdoc pages have none.
pub(crate) fn objects(page: &Doc) -> Vec<Entry<RustSig>> {
    let Some(head) = Head::parse(page) else {
        return vec![];
    };
    let entry = if head.is_module() {
        ModulePage::new(head).entry()
    } else if let Some(kind) = ItemKind::of(head.kind()) {
        ItemPage::new(head, kind).entry()
    } else {
        head.bare_entry()
    };
    vec![entry]
}

/// A rustdoc page that passed the generator check: the body class names its kind.
pub(crate) struct Head<'a> {
    /// The page's root element.
    node: Node<'a>,
    /// The body class word that names the page's kind (`mod`, `struct`, `fn`, ...).
    kind: String,
    /// The module path of a module page, or of the module that holds an item.
    module: String,
    /// The item's name, or for a module page its last path segment.
    name: String,
    /// The rustdoc version of the page.
    version: Option<String>,
}

impl<'a> Head<'a> {
    /// The generator meta tag that marks a rustdoc page.
    const GENERATOR: &'static str = "meta[name=generator]";
    /// The body, whose class names the page's kind.
    const BODY: &'static str = "body";
    /// The title, which names the item and its module.
    const TITLE: &'static str = "title";
    /// The meta tag that carries the rustdoc version.
    const VARS: &'static str = "meta[name=rustdoc-vars]";
    /// The docstring of the item or module, at the top of the page.
    const DOCS: &'static str = "details.top-doc .docblock";

    /// Reads the head of a rustdoc page; none when the document is not a rustdoc item or module.
    pub(crate) fn parse(src: &'a Doc) -> Option<Self> {
        let node = Node(src.root());
        let generator = node.first(Self::GENERATOR)?;
        if generator.attr("content") != Some("rustdoc") {
            return None;
        }
        let body = node.first(Self::BODY)?;
        let kind = body
            .attr("class")
            .unwrap_or("")
            .split_whitespace()
            .find(|c| *c != "rustdoc" && *c != "crate")?
            .to_string();
        let title = node
            .first(Self::TITLE)?
            .text_without(Skip::Nothing.selectors());
        let title = title.strip_suffix(" - Rust").unwrap_or(&title).to_string();
        let version = node
            .first(Self::VARS)
            .and_then(|m| m.attr("data-rustdoc-version"))
            .and_then(|v| v.split_whitespace().next().map(str::to_string));
        let (name, module) = if kind == "mod" {
            if title.contains(' ') {
                return None;
            }
            let name = title.rsplit("::").next().unwrap_or(&title).to_string();
            (name, title)
        } else {
            let (name, module) = title.split_once(" in ")?;
            (name.trim().to_string(), module.trim().to_string())
        };
        Some(Self {
            node,
            kind,
            module,
            name,
            version,
        })
    }

    /// The page's root element.
    pub(crate) fn node(&self) -> Node<'a> {
        self.node
    }

    /// The body class word that names the page's kind.
    pub(crate) fn kind(&self) -> &str {
        &self.kind
    }

    /// True for a module page.
    pub(crate) fn is_module(&self) -> bool {
        self.kind == "mod"
    }

    /// The module path of a module page, or of the module that holds an item.
    pub(crate) fn module(&self) -> &str {
        &self.module
    }

    /// The item's name, or for a module page its last path segment.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The crate name: the first segment of the module path.
    pub(crate) fn krate(&self) -> &str {
        self.module.split("::").next().unwrap_or("")
    }

    /// The rustdoc version the page was written by.
    pub(crate) fn version(&self) -> Option<String> {
        self.version.clone()
    }

    /// The page's own docstring.
    pub(crate) fn docs(&self) -> Option<String> {
        self.node
            .first(Self::DOCS)
            .map(|d| d.text_without(Skip::Nothing.selectors()))
    }

    /// The text of the item-level element that the selector names, whitespace collapsed.
    pub(crate) fn item_text(&self, css: &str) -> Option<String> {
        self.node
            .all(css)
            .into_iter()
            .find(|e| !in_member(*e))
            .map(|e| collapse_whitespace(&e.raw_text_without(Skip::Nothing.selectors())))
    }

    /// The entry of a page the reader has no object for: it names the page and carries its
    /// version, and yields no symbol.
    pub(crate) fn bare_entry(&self) -> Entry<RustSig> {
        let path = format!("{}::{}", self.module, self.name);
        Entry {
            name: self.name.clone(),
            sig: RustSig {
                draft: None,
                notes: super::model::Notes {
                    version: self.version(),
                    ..Default::default()
                },
            },
            ..Entry::new("other", path, vec![], RustSig::default())
        }
    }
}

/// Where a resolved name points: its origin and, when known, its public path.
#[derive(Clone)]
pub(crate) struct Resolved {
    /// Whether the target is the analysed crate, the standard library or another crate.
    pub(crate) origin: Origin,
    /// The target's public path.
    pub(crate) target: Option<String>,
}

impl Resolved {
    /// The origin of a path: the analysed crate, the standard library, or another crate.
    pub(crate) fn of_path(path: &str, krate: &str) -> Self {
        let first = path.split("::").next().unwrap_or(path);
        let origin = if first == krate {
            Origin::Internal
        } else if Names::STD_CRATES.contains(&first) {
            Origin::Builtin
        } else {
            Origin::External
        };
        Self {
            origin,
            target: Some(path.to_string()),
        }
    }
}

/// The documented items a page links to, keyed by the text of the link.
pub(crate) struct Names(HashMap<String, Resolved>);

impl Names {
    /// The links of a page, each with the `title` that names the item it points at.
    const LINKS: &'static str = "a[title]";
    /// Kind words rustdoc puts in the `title` of a link to an item.
    const LINK_KINDS: &'static [&'static str] = &[
        "struct",
        "enum",
        "union",
        "trait",
        "traitalias",
        "fn",
        "type",
        "constant",
        "static",
        "macro",
        "derive",
        "attr",
        "mod",
        "primitive",
    ];
    /// The crates whose items are the standard library's.
    pub(crate) const STD_CRATES: &'static [&'static str] =
        &["std", "core", "alloc", "proc_macro", "test"];

    /// The links of a page's root element, the first link of each text winning.
    pub(crate) fn of(root: Node<'_>, krate: &str) -> Self {
        let links: Vec<(String, Resolved)> = root
            .all(Self::LINKS)
            .into_iter()
            .filter_map(|a| {
                let (kind, path) = a.attr("title")?.split_once(' ')?;
                if !Self::LINK_KINDS.contains(&kind) {
                    return None;
                }
                let text = a.text_without(Skip::Nothing.selectors());
                (!text.is_empty()).then(|| (text, Resolved::of_path(path, krate)))
            })
            .collect();
        // Collected last to first, so that the first link of each text is the one kept.
        Self(links.into_iter().rev().collect())
    }

    /// The link a name resolves to, if the page links to it.
    pub(crate) fn get(&self, name: &str) -> Option<&Resolved> {
        self.0.get(name)
    }
}

#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
