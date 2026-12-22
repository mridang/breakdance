//! One rustdoc page. The page spec names every element the reader takes: the generator, body
//! class, title and version of the page, the crate version, the docstring and the dyn note; the
//! declaration with its where-clause and attributes; the item-level badges; the links; and the
//! re-exports, fields, variants, trait items and impl blocks with the items each one holds.
//! `RustPage` and `Element` are views that give those values their Rust meaning.

use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Child, Node, Page};
use crate::languages::rust::decl::Text;
use crate::model::{Deprecation, Kind, Location};
use std::collections::BTreeMap;

/// The where-clause of a declaration or heading, left out of its text.
const WHERE: &[&str] = &[".where"];

/// Rustdoc's chrome in a field or variant heading: links, badges, source links and buttons.
const CHROME: &[&str] = &[".where, .comment, .anchor, .rightside, .src, .since, button"];

/// An item-level badge: its text, unless it sits inside a member's section.
const BADGE: Record = Record::new(&[Field::itself("text", Read::With(RustPage::top))]);

/// An associated item of a trait or an impl: its id, heading, where-clause, docs and badge.
const ASSOC: Record = Record::new(&[
    Field::itself("id", Read::Attr("id")),
    Field::within("heading", "h4.code-header", Read::Text).skipping(WHERE),
    Field::within("where", "h4.code-header .where", Read::Text),
    Field::itself("docs", Read::With(RustPage::docblock)),
    Field::within("deprecated", ".stab.deprecated", Read::Text),
    Field::within("source", "a.src", Read::Attr("href")),
]);

/// The items of an impl block, inside the `details` that wraps the block.
const ITEMS: &[Section] = &[Section::new(
    ".impl-items section.method, .impl-items section.associatedtype, \
     .impl-items section.associatedconstant",
    "item",
    ASSOC,
)];

/// An impl block: its header and where-clause.
const IMPL: Record = Record::new(&[
    Field::within("header", "h3.code-header", Read::Text).skipping(WHERE),
    Field::within("where", "h3.code-header .where", Read::Text),
]);

/// The attributes a declaration writes before its item keyword, read from the `code` of its
/// `pre`. Rustdoc writes the attributes of variants and fields after the keyword, inside the
/// braces, so only the attribute lines that open the code belong to the item.
struct HeadAttributes;

impl HeadAttributes {
    /// The attribute lines at the head of the code, each as its text, in document order.
    fn read(code: Node<'_>) -> Vec<String> {
        code.nodes()
            .into_iter()
            .take_while(|child| match child {
                Child::Text(text) => text.trim().is_empty(),
                Child::Element(el) => el.has_class("code-attribute"),
            })
            .filter_map(|child| match child {
                Child::Element(el) => Some(el.text()),
                Child::Text(_) => None,
            })
            .collect()
    }
}

/// The page: its own values, and every member section.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("generator", "meta[name=generator]", Read::Attr("content")),
        Field::within("class", "body", Read::Attr("class")),
        Field::within("title", "title", Read::Text),
        Field::within(
            "version",
            "meta[name=rustdoc-vars]",
            Read::Attr("data-rustdoc-version"),
        ),
        Field::within("crate_version", ".sidebar-crate .version", Read::Text),
        Field::within("docs", "details.top-doc .docblock", Read::Text),
        Field::within("dyn", ".dyn-compatibility-info", Read::Text),
        Field::within("source", ".main-heading a.src", Read::Attr("href")),
    ]),
    &[
        Section::new(
            "pre.item-decl code",
            "decl",
            Record::new(&[
                Field::itself("raw", Read::Raw).skipping(WHERE),
                Field::within("where", ".where", Read::Text),
                Field::itself("attributes", Read::Each(HeadAttributes::read)).many(),
            ]),
        ),
        Section::new(".stab.deprecated", "deprecated", BADGE).requiring("text"),
        Section::new(".stab.portability", "portability", BADGE).requiring("text"),
        Section::new(
            "a[title]",
            "link",
            Record::new(&[
                Field::itself("title", Read::Attr("title")),
                Field::itself("text", Read::Text),
            ]),
        ),
        Section::new(
            "dl.reexports > dt",
            "reexport",
            Record::new(&[
                Field::itself("text", Read::Text),
                Field::within("target", "a[title]", Read::Attr("title")),
            ]),
        ),
        Section::new(
            "span.structfield",
            "field",
            Record::new(&[
                Field::itself("id", Read::Attr("id")),
                Field::within("code", "code", Read::Text).skipping(CHROME),
                Field::itself("docs", Read::With(RustPage::docblock)),
                Field::within("deprecated", ".stab.deprecated", Read::Text),
            ]),
        )
        .requiring("code"),
        Section::new(
            "section.variant",
            "variant",
            Record::new(&[
                Field::itself("id", Read::Attr("id")),
                Field::within("head", "h3.code-header", Read::Text).skipping(CHROME),
                Field::within("attributes", "h3.code-header .code-attribute", Read::Text).many(),
                Field::itself("docs", Read::With(RustPage::docblock)),
            ]),
        ),
        Section::new(
            "div.sub-variant",
            "subvariant",
            Record::new(&[
                Field::itself("id", Read::Attr("id")),
                Field::within("fields", ".sub-variant-field code", Read::Text)
                    .skipping(CHROME)
                    .many(),
            ]),
        ),
        Section::new(
            "div.methods > section, div.methods > details > summary > section",
            "method",
            ASSOC,
        ),
        Section::new("#implementations-list section.impl", "inherent", IMPL)
            .requiring("header")
            .nested_in("details", ITEMS),
        Section::new("#trait-implementations-list section.impl", "trait", IMPL)
            .requiring("header")
            .nested_in("details", ITEMS),
        Section::new("#synthetic-implementations-list section.impl", "auto", IMPL)
            .requiring("header"),
        Section::new(
            "#blanket-implementations-list section.impl",
            "blanket",
            IMPL,
        )
        .requiring("header"),
        Section::new("#implementors-list section.impl", "implementor", IMPL).requiring("header"),
    ],
);

/// One rustdoc page as read: the kind its body class names, its module and name, its links and
/// the values its spec read.
pub(crate) struct RustPage {
    /// The body class word that names the page's kind, such as `mod`, `struct` or `fn`.
    kind: String,
    /// The module path of a module page, or of the module that holds an item.
    pub(crate) module: String,
    /// The item's name, or a module's last path segment.
    pub(crate) name: String,
    /// The text each link shows, with the path its title names; the first link of a text wins.
    pub(crate) links: BTreeMap<String, String>,
    /// The values the page spec read.
    values: PageValues,
}

impl RustPage {
    /// The item pages read, by body class word: the symbol kind, and the keyword the declaration
    /// spells before the name. A link's title names an item by one of these words, `mod` or
    /// `primitive`.
    const ITEMS: &'static [(&'static str, Kind, &'static str)] = &[
        ("struct", Kind::Struct, "struct"),
        ("enum", Kind::Enum, "enum"),
        ("union", Kind::Union, "union"),
        ("trait", Kind::Trait, "trait"),
        ("traitalias", Kind::Trait, "trait"),
        ("fn", Kind::Function, "fn"),
        ("type", Kind::TypeAlias, "type"),
        ("constant", Kind::Constant, "const"),
        ("static", Kind::Variable, "static"),
        ("macro", Kind::Macro, "macro"),
        ("derive", Kind::Macro, "macro"),
        ("attr", Kind::Macro, "macro"),
    ];

    /// Reads one page; none when it is not a rustdoc page, or is a module page whose title is not
    /// a path, or an item page whose title names no module.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let html = Page::parse(text);
        let values = PAGE.read(Node(html.root()))?;
        let own = &values.own;
        own.text("generator").filter(|g| *g == "rustdoc")?;
        let classes = own.text("class")?;
        let kind = classes
            .split_whitespace()
            .find(|c| !matches!(*c, "rustdoc" | "crate"))?;
        let title = own.text("title")?;
        let title = title.strip_suffix(" - Rust").unwrap_or(title);
        let (name, module) = match kind {
            "mod" if title.contains(' ') => return None,
            "mod" => (title.rsplit("::").next().unwrap_or(title), title),
            _ => title
                .split_once(" in ")
                .map(|(n, m)| (n.trim(), m.trim()))?,
        };
        let links = values.of_kind("link").into_iter().rev().filter_map(|link| {
            let (kind, path) = link.values.text("title")?.split_once(' ')?;
            let text = link.values.text("text").filter(|t| !t.is_empty())?;
            let item = Self::ITEMS.iter().any(|(word, _, _)| *word == kind);
            let linked = item || matches!(kind, "mod" | "primitive");
            linked.then(|| (text.to_string(), path.to_string()))
        });
        Some(Self {
            kind: kind.to_string(),
            module: module.to_string(),
            name: name.to_string(),
            links: links.collect(),
            values,
        })
    }

    /// The text of a badge, unless it sits inside a member's section rather than the page's main
    /// section.
    fn top(node: Node<'_>) -> Option<String> {
        let sections = node
            .ancestors()
            .into_iter()
            .filter(|a| a.tag() == "section");
        let main = sections
            .into_iter()
            .all(|a| a.attr("id") == Some("main-content"));
        main.then(|| node.text())
    }

    /// The docblock after a member, or after the `summary` that holds it.
    fn docblock(node: Node<'_>) -> Option<String> {
        let anchor = node
            .parent()
            .filter(|p| p.tag() == "summary")
            .unwrap_or(node);
        let next = anchor.next_siblings().into_iter().next()?;
        next.has_class("docblock").then(|| next.text())
    }

    /// One of the page's own values.
    pub(crate) fn own(&self, field: &str) -> Option<&str> {
        self.values.own.text(field)
    }

    /// The rustdoc version the page was written by.
    pub(crate) fn version(&self) -> Option<String> {
        let version = self.own("version")?.split_whitespace().next();
        version.map(String::from)
    }

    /// True for a module page.
    pub(crate) fn is_module(&self) -> bool {
        self.kind == "mod"
    }

    /// The crate: the first segment of the module path.
    pub(crate) fn krate(&self) -> &str {
        self.module.split("::").next().unwrap_or("")
    }

    /// True for the crate root's module page.
    pub(crate) fn is_root(&self) -> bool {
        self.is_module() && self.module == self.krate()
    }

    /// True when a path names an item of the page's crate.
    pub(crate) fn is_own(&self, path: &str) -> bool {
        path.split("::").next() == Some(self.krate())
    }

    /// The symbol kind and the declaration keyword of an item page; none for other pages.
    pub(crate) fn item(&self) -> Option<(Kind, &'static str)> {
        let found = Self::ITEMS.iter().find(|(word, _, _)| *word == self.kind);
        found.map(|(_, kind, keyword)| (*kind, *keyword))
    }

    /// The members of one kind, in document order.
    pub(crate) fn of(&self, kind: &str) -> Vec<Element<'_>> {
        self.values.of_kind(kind).into_iter().map(Element).collect()
    }

    /// The first member of one kind.
    pub(crate) fn first(&self, kind: &str) -> Option<Element<'_>> {
        self.of(kind).into_iter().next()
    }

    /// A field of the declaration, empty when there is none.
    pub(crate) fn decl(&self, field: &str) -> &str {
        self.first("decl").map_or("", |d| d.text(field))
    }

    /// The attributes above the declaration, without their `#[` and `]`.
    pub(crate) fn attributes(&self) -> Vec<String> {
        let decl = self.first("decl");
        let lines = decl.map_or(&[][..], |d| d.0.values.list("attributes"));
        let bare = lines
            .iter()
            .map(|l| l.trim_start_matches("#[").trim_end_matches(']'));
        bare.map(String::from).collect()
    }

    /// The text of the first item-level badge of a kind, `deprecated` or `portability`.
    pub(crate) fn badge(&self, kind: &str) -> Option<&str> {
        self.first(kind).and_then(|b| b.0.values.text("text"))
    }

    /// Where the page's item or module is defined, from its heading's source link.
    pub(crate) fn location(&self) -> Option<Location> {
        Source(self.own("source")?)
            .located()
            .map(|(_, location)| location)
    }

    /// Where a field or variant of the page's item is defined, when that is known from the item's
    /// source link alone: a link whose range is one line holds every member on that line. A longer
    /// range does not say which of its lines is which member's.
    pub(crate) fn member_line(&self) -> Option<Location> {
        let source = Source(self.own("source")?);
        source.single_line().then(|| self.location())?
    }

    /// The workspace crate whose sources the page's item is defined in, when that is not the
    /// page's own crate: the page is a re-export of another crate's module.
    pub(crate) fn declared_in(&self) -> Option<&str> {
        let (declaring, _) = Source(self.own("source")?).located()?;
        (declaring != self.krate()).then_some(declaring)
    }

    /// The own modules a module page re-exports with a glob, as `pub use self::gl::*;`.
    pub(crate) fn glob_reexports(&self) -> Vec<&str> {
        let listed = self.values.of_kind("reexport").into_iter();
        listed
            .filter(|re| re.values.text("text").is_some_and(|t| Text(t).is_glob()))
            .filter_map(|re| re.values.text("target")?.split_once(' ').map(|t| t.1))
            .filter(|path| self.is_own(path))
            .collect()
    }

    /// The re-exports a module page lists, each with the name it exports and the path its link
    /// names; globs are left out.
    pub(crate) fn reexports(&self) -> Vec<(&str, Option<&str>)> {
        let listed = self.values.of_kind("reexport").into_iter();
        listed
            .filter_map(|re| {
                let name = Text(re.values.text("text")?).export()?;
                let target = re.values.text("target").and_then(|t| t.split_once(' '));
                Some((name, target.map(|(_, path)| path)))
            })
            .collect()
    }
}

/// One member of a page: a field, variant, associated item or impl block.
#[derive(Clone, Copy)]
pub(crate) struct Element<'a>(&'a Member);

impl<'a> Element<'a> {
    /// The text of a field, empty when it has none.
    pub(crate) fn text(self, field: &str) -> &'a str {
        self.opt(field).unwrap_or("")
    }

    /// The text of a field.
    pub(crate) fn opt(self, field: &str) -> Option<&'a str> {
        self.0.values.text(field)
    }

    /// The texts of a list field.
    pub(crate) fn list(self, field: &str) -> &'a [String] {
        self.0.values.list(field)
    }

    /// The element's id after `prefix`, empty when it does not start with it.
    pub(crate) fn name(self, prefix: &str) -> &'a str {
        self.text("id").strip_prefix(prefix).unwrap_or("")
    }

    /// The docblock that follows the element.
    pub(crate) fn docs(self) -> Option<String> {
        self.opt("docs").map(String::from)
    }

    /// The deprecation the element's badge records.
    pub(crate) fn deprecation(self) -> Option<Deprecation> {
        self.opt("deprecated")
            .map(|badge| Text(badge).deprecation())
    }

    /// Where the element is defined, from its own source link into the sources of `krate`.
    pub(crate) fn location(self, krate: &str) -> Option<Location> {
        Source(self.opt("source")?).location(krate)
    }

    /// The items nested under an impl block.
    pub(crate) fn items(self) -> Vec<Element<'a>> {
        self.0.children.iter().map(Element).collect()
    }
}

/// The href of a source link, such as `../src/demo/lib.rs.html#20-22`.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a>(pub(crate) &'a str);

impl<'a> Source<'a> {
    /// The file and first line the link points at in the sources of `krate`; none for a link
    /// into another crate's sources.
    pub(crate) fn location(self, krate: &str) -> Option<Location> {
        let (declaring, location) = self.located()?;
        (declaring == krate).then_some(location)
    }

    /// Whether the link's anchor names one line, as `#3` and `#3-3` do.
    fn single_line(self) -> bool {
        let anchor = self.0.split_once('#').map_or("", |(_, anchor)| anchor);
        let (first, last) = anchor.split_once('-').unwrap_or((anchor, anchor));
        first == last
    }

    /// The crate whose sources the link points into, with the file and first line there; none
    /// for a link that does not point into the sources of a crate documented next to the page,
    /// such as one into the standard library's. Rustdoc writes paths relative to the crate
    /// root's directory, which is `src/` in a package, and spells a parent directory `up`.
    pub(crate) fn located(self) -> Option<(&'a str, Location)> {
        let (path, anchor) = self.0.split_once('#')?;
        let path = path.trim_start_matches("../").strip_prefix("src/")?;
        let (krate, path) = path.split_once('/')?;
        let path = path.strip_suffix(".html")?;
        let line: u32 = anchor.split('-').next()?.parse().ok()?;
        let segments = path
            .split('/')
            .fold(vec!["src"], |kept, segment| match segment {
                "up" => kept[..kept.len().saturating_sub(1)].to_vec(),
                _ => kept.into_iter().chain([segment]).collect(),
            });
        Some((
            krate,
            Location {
                linked: false,
                file: segments.join("/"),
                line: Some(line),
            },
        ))
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
