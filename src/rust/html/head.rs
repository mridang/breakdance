//! The head of a rustdoc page: its kind, module path, item name and rustdoc version, and the
//! reads every page shares (docstring, item-level badges).

use super::node::{Node, Skip};
use super::rust_sig::RustSig;
use crate::base::html::{Entry, Page as Doc, collapse_whitespace};

/// A rustdoc page that passed the generator check: the body class names its kind.
pub(crate) struct Head<'a> {
    node: Node<'a>,
    kind: String,
    module: String,
    name: String,
    version: Option<String>,
}

impl<'a> Head<'a> {
    const GENERATOR: &'static str = "meta[name=generator]";
    const BODY: &'static str = "body";
    const TITLE: &'static str = "title";
    const VARS: &'static str = "meta[name=rustdoc-vars]";
    const DOCS: &'static str = "details.top-doc .docblock";

    /// Reads the head of a rustdoc page; none when the document is not a rustdoc item or module.
    pub(crate) fn parse(src: &'a Doc) -> Option<Self> {
        let node = Node::wrap(src.root());
        let generator = node.first(Self::GENERATOR)?;
        if generator.attr_opt("content") != Some("rustdoc") {
            return None;
        }
        let body = node.first(Self::BODY)?;
        let kind = body
            .attr("class")
            .split_whitespace()
            .find(|c| *c != "rustdoc" && *c != "crate")?
            .to_string();
        let title = node.first(Self::TITLE)?.text(Skip::Nothing);
        let title = title.strip_suffix(" - Rust").unwrap_or(&title).to_string();
        let version = node
            .first(Self::VARS)
            .map(|m| m.attr("data-rustdoc-version"))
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

    pub(crate) fn node(&self) -> Node<'a> {
        self.node
    }

    /// The body class word that names the page's kind (`mod`, `struct`, `fn`, ...).
    pub(crate) fn kind(&self) -> &str {
        &self.kind
    }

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

    pub(crate) fn version(&self) -> Option<String> {
        self.version.clone()
    }

    /// The entry of a page the reader has no object for: it names the page and carries its
    /// version, and yields no symbol.
    pub(crate) fn bare_entry(&self) -> Entry<RustSig> {
        let path = format!("{}::{}", self.module, self.name);
        let mut e = Entry::new("other", path, vec![], RustSig::default());
        e.name = self.name.clone();
        e.sig.notes.version = self.version();
        e
    }

    /// The page's own docstring.
    pub(crate) fn docs(&self) -> Option<String> {
        self.node.first(Self::DOCS).map(|d| d.text(Skip::Nothing))
    }

    /// The first match of the selector that belongs to the item itself, not to a member.
    pub(crate) fn item_level(&self, css: &str) -> Option<Node<'a>> {
        self.node.select(css).into_iter().find(|e| !e.in_member())
    }

    /// The text of the item-level element that the selector names, whitespace collapsed.
    pub(crate) fn item_text(&self, css: &str) -> Option<String> {
        self.item_level(css)
            .map(|e| collapse_whitespace(&e.raw_text(Skip::Nothing)))
    }
}
