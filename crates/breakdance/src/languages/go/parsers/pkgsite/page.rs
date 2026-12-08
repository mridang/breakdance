//! One pkg.go.dev package page. The page spec names every element the reader takes: the title,
//! the import path the header shows and the overview paragraphs; each heading that names an
//! object, with the declarations, paragraphs and links of the blocks after it; and each
//! declaration of the constants and variables sections, with the paragraphs after it. `Package`,
//! `Object` and `Block` give those values their Go meaning.

use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Child, Node, Page};
use crate::languages::go::decl::{Func, TypeDecl, ValueDecl};
use crate::model::Location;
use anyhow::{Result, anyhow};
use std::collections::BTreeMap;

/// The blocks an object's heading may be followed by: declarations, the wrappers pkg.go.dev puts
/// them in, paragraphs and lists.
const BLOCKS: &str = "pre, div.Documentation-declaration, p, ul, ol";

/// The siblings after a constant or variable declaration, up to the next declaration.
const UNTIL_PRE: &str = ":not(pre)";

/// The page: its title, import path and overview, its object headings and its value blocks.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("title", "title", Read::Text),
        Field::within(
            "path",
            "[data-test-id=\"UnitHeader-importPath\"]",
            Read::Text,
        ),
        Field::within("overview", ".Documentation-overview p", Read::Text).many(),
    ]),
    &[
        Section::new(
            "h3[data-kind], h4[data-kind]",
            "heading",
            Record::new(&[
                Field::itself("id", Read::Attr("id")),
                Field::itself("kind", Read::Attr("data-kind")),
                Field::within("source", "a.Documentation-source", Read::Attr("href")),
                Field::after("docs", BLOCKS, Read::With(Block::paragraph)).many(),
                Field::after("decls", BLOCKS, Read::With(Block::code)).many(),
                Field::after("links", BLOCKS, Read::Each(Block::links)).many(),
            ]),
        ),
        Section::new(
            "section.Documentation-constants pre, section.Documentation-variables pre, \
             div.Documentation-typeConstant pre, div.Documentation-typeVariable pre",
            "value",
            Record::new(&[
                Field::itself("decls", Read::Raw).many(),
                Field::after("docs", UNTIL_PRE, Read::With(Block::paragraph)).many(),
                Field::itself("links", Read::Each(Block::links)).many(),
                Field::after("doc links", UNTIL_PRE, Read::Each(Block::links)).many(),
            ]),
        ),
    ],
);

/// One package page as read: its import path and name, and its values.
pub(crate) struct Package {
    /// The import path.
    path: String,
    /// The package name.
    name: String,
    /// The values the page spec read.
    values: PageValues,
}

impl Package {
    /// Reads one page. The import path is the header's, else the title's; a page with neither
    /// is an error. The name is the title's, else the import path's last segment.
    pub(crate) fn read(text: &str) -> Result<Self> {
        let html = Page::parse(text);
        let values = PAGE
            .read(Node(html.root()))
            .ok_or_else(|| anyhow!("unread page"))?;
        let title = values.own.text("title").unwrap_or("");
        let parts: Vec<&str> = title.split(" - ").collect();
        let header = values.own.text("path");
        let header = header.map(|t| t.split_once(':').map_or(t, |(_, path)| path.trim()));
        let path = header
            .or_else(|| parts.get(1).copied().filter(|_| parts.len() >= 3))
            .filter(|path| !path.is_empty())
            .ok_or_else(|| anyhow!("go HTML page has no import path (pkg.go.dev layout)"))?
            .to_string();
        let name = match parts[0].strip_suffix(" package") {
            Some(name) => name.to_string(),
            None => path.rsplit('/').next().unwrap_or("").to_string(),
        };
        Ok(Self { path, name, values })
    }

    /// The import path.
    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    /// The package name.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// True when the import path has an `internal` segment.
    pub(crate) fn internal(&self) -> bool {
        self.path.split('/').any(|segment| segment == "internal")
    }

    /// The overview paragraphs, joined by blank lines.
    pub(crate) fn doc(&self) -> String {
        self.values.own.list("overview").join("\n\n")
    }

    /// The objects of the page: its headings in document order, then its value blocks.
    pub(crate) fn objects(&self) -> Vec<Object<'_>> {
        let members = ["heading", "value"].map(|kind| self.values.of_kind(kind));
        members
            .into_iter()
            .flatten()
            .map(|member| Object::new(self, member))
            .collect()
    }
}

/// One documented object: a heading and the blocks after it, or a value declaration.
pub(crate) struct Object<'a> {
    /// The page it is on.
    pub(crate) page: &'a Package,
    /// The values read for it.
    member: &'a Member,
    /// The qualified name each link text of its blocks points at; a later link wins.
    links: BTreeMap<String, String>,
}

impl<'a> Object<'a> {
    /// The object a member of the page reads as.
    fn new(page: &'a Package, member: &'a Member) -> Self {
        let pairs = ["links", "doc links"].map(|field| member.values.list(field));
        let links = pairs.into_iter().flatten().filter_map(|pair| {
            let (text, href) = pair.split_once(' ')?;
            Some((text.to_string(), Block::target(href, &page.path)?))
        });
        Self {
            page,
            member,
            links: links.collect(),
        }
    }

    /// The heading's id, such as `Client.Fetch`.
    pub(crate) fn id(&self) -> &'a str {
        self.member.values.text("id").unwrap_or("")
    }

    /// `value` for a value block, otherwise the heading's `data-kind`, such as `function`.
    pub(crate) fn kind(&self) -> &'a str {
        match self.member.kind {
            "value" => "value",
            _ => self.member.values.text("kind").unwrap_or(""),
        }
    }

    /// The type a method heading names as its receiver, the id before its first `.`.
    pub(crate) fn owner(&self) -> &'a str {
        self.id().split('.').next().unwrap_or("")
    }

    /// The paragraphs after the heading or declaration, joined by blank lines.
    pub(crate) fn docs(&self) -> String {
        self.member.values.list("docs").join("\n\n")
    }

    /// Where the heading's source link says the object is defined, relative to the root of
    /// `module`: the directory of the package under the module, and the file the link names.
    /// None for an object without a source link, or a package outside the module.
    pub(crate) fn location(&self, module: &str) -> Option<Location> {
        let source = Source(self.member.values.text("source")?);
        let path = self.page.path.as_str();
        let dir = match path.strip_prefix(module)? {
            "" => "",
            rest => rest.strip_prefix('/')?,
        };
        let file = source.file()?;
        let file = match dir {
            "" => file.to_string(),
            dir => format!("{dir}/{file}"),
        };
        Some(Location {
            file,
            line: source.line(),
        })
    }

    /// The qualified name each link text points at.
    pub(crate) fn links(&self) -> &BTreeMap<String, String> {
        &self.links
    }

    /// The declaration texts, in order.
    fn decls(&self) -> &'a [String] {
        self.member.values.list("decls")
    }

    /// The function or method a function or method heading declares.
    pub(crate) fn function(&self) -> Option<Func> {
        matches!(self.kind(), "function" | "method").then_some(())?;
        Func::parse(self.decls().first()?)
    }

    /// The named type a type heading declares.
    pub(crate) fn type_decl(&self) -> Option<TypeDecl> {
        (self.kind() == "type").then_some(())?;
        TypeDecl::parse(self.decls().first()?)
    }

    /// The constants and variables: every declaration of a value block, and every declaration
    /// after the first of a function, method or type heading.
    pub(crate) fn values(&self) -> Vec<ValueDecl> {
        let decls = match self.kind() {
            "value" => self.decls(),
            "function" | "method" | "type" => self.decls().get(1..).unwrap_or(&[]),
            _ => &[],
        };
        decls
            .iter()
            .flat_map(|decl| ValueDecl::parse(decl))
            .collect()
    }

    /// The docs of the values: a value block's paragraphs; a heading's belong to its object.
    pub(crate) fn value_docs(&self) -> String {
        match self.kind() {
            "value" => self.docs(),
            _ => String::new(),
        }
    }

    /// Why the object cannot be read: it has no declaration, an unknown kind, or a declaration
    /// that does not parse.
    pub(crate) fn warning(&self) -> Option<String> {
        let id = self.id();
        let understood = match self.kind() {
            _ if self.decls().is_empty() => return Some(format!("{id}: no declaration block")),
            "value" => true,
            "function" | "method" => self.function().is_some(),
            "type" => self.type_decl().is_some(),
            kind => return Some(format!("{id}: unknown data-kind `{kind}`")),
        };
        (!understood).then(|| format!("{id}: declaration not understood"))
    }
}

/// The href of a heading's source link: a local pkgsite's `/files/…/lib.go#L21`, a forge's
/// `…/blob/v1.0.0/lib.go#L21`, or the Go source browser's `…/lib.go;l=21`.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a>(pub(crate) &'a str);

impl<'a> Source<'a> {
    /// The marks a line number follows in the hosts pkgsite links to.
    const LINES: [&'static str; 3] = ["#L", ";l=", "#lines-"];

    /// The name of the `.go` file the link points at.
    pub(crate) fn file(self) -> Option<&'a str> {
        let path = self.0.split(['#', ';', '?']).next()?;
        let name = path.rsplit('/').next()?;
        name.ends_with(".go").then_some(name)
    }

    /// The line the link points at, the first of a range.
    pub(crate) fn line(self) -> Option<u32> {
        let after = Self::LINES
            .iter()
            .find_map(|mark| self.0.rsplit_once(mark))?;
        let digits = after.1.split(|c: char| !c.is_ascii_digit()).next()?;
        digits.parse().ok()
    }
}

/// The reads of the blocks after a heading or a value declaration.
struct Block;

impl Block {
    /// The text of a paragraph; other blocks have none.
    fn paragraph(block: Node<'_>) -> Option<String> {
        (block.tag() == "p").then(|| block.text())
    }

    /// The declaration a block holds, as written: a `pre`, or the first `pre` of a wrapper.
    fn code(block: Node<'_>) -> Option<String> {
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
    fn links(block: Node<'_>) -> Vec<String> {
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
    fn target(href: &str, own: &str) -> Option<String> {
        let site = ["https://pkg.go.dev", "http://pkg.go.dev"];
        let href = site
            .iter()
            .find_map(|s| href.strip_prefix(s))
            .unwrap_or(href);
        let (path, name) = href.split_once('#')?;
        if name.is_empty() || name.contains('.') {
            return None;
        }
        let segments = path.trim_start_matches('/').split('/');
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
#[path = "page.test.rs"]
mod tests;
