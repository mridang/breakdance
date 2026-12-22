//! The Go package model every generator's reader fills: a package with its import path, name,
//! overview and objects, and each object with its heading id, kind, source link, docs, declaration
//! text and the names its links resolve to. `convert` builds the snapshot from it, so a reader only
//! has to fill these values from its own markup.

use super::blocks::Block;
use super::decl::{Func, TypeDecl, ValueDecl};
use crate::base::html::blob_location;
use crate::model::Location;
use std::collections::BTreeMap;

/// One package page as read: its tool, import path and name, its overview and its objects.
pub(crate) struct Package {
    /// The tool that wrote the page, as the snapshot's source names it.
    tool: &'static str,
    /// The import path.
    path: String,
    /// The package name.
    name: String,
    /// The overview paragraphs, joined by blank lines.
    doc: String,
    /// The objects of the page: its headings in document order, then its value blocks.
    objects: Vec<Object>,
    /// The `.go` files the page lists for the package, when it lists them.
    files: Vec<String>,
}

impl Package {
    /// A package read from a page.
    pub(crate) fn new(
        tool: &'static str,
        path: String,
        name: String,
        doc: String,
        objects: Vec<Object>,
    ) -> Self {
        Self {
            tool,
            path,
            name,
            doc,
            objects,
            files: Vec::new(),
        }
    }

    /// The package with the `.go` files its page lists.
    pub(crate) fn with_files(self, files: Vec<String>) -> Self {
        Self { files, ..self }
    }

    /// The file a declaration without a source link is in, when the page lists one file for the
    /// whole package: the file under the root of `module`, with no line. None when the page lists
    /// no file or several, or the package is outside the module.
    pub(crate) fn sole_file(&self, module: &str) -> Option<Location> {
        let [file] = self.files.as_slice() else {
            return None;
        };
        let dir = match self.path.strip_prefix(module)? {
            "" => "",
            rest => rest.strip_prefix('/')?,
        };
        let file = match dir {
            "" => file.clone(),
            dir => format!("{dir}/{file}"),
        };
        Some(Location {
            linked: false,
            file,
            line: None,
        })
    }

    /// The tool that wrote the page.
    pub(crate) fn tool(&self) -> &'static str {
        self.tool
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
    pub(crate) fn doc(&self) -> &str {
        &self.doc
    }

    /// The objects of the page, in order.
    pub(crate) fn objects(&self) -> &[Object] {
        &self.objects
    }
}

/// One documented object: a heading and the blocks after it, or a value declaration.
pub(crate) struct Object {
    /// The import path of the page it is on, which its links and location resolve against.
    page_path: String,
    /// The heading's id, such as `Client.Fetch`; empty for a value block.
    id: String,
    /// `value` for a value block, otherwise the heading's kind, such as `function`.
    kind: String,
    /// The href of the heading's source link, if it has one.
    source: Option<String>,
    /// The paragraphs after the heading or declaration, joined by blank lines.
    docs: String,
    /// The declaration texts, in order.
    decls: Vec<String>,
    /// The qualified name each link text of its blocks points at; a later link wins.
    links: BTreeMap<String, String>,
}

impl Object {
    /// An object of the page at `page_path`, with its links given as `text href` pairs in order,
    /// resolved to the qualified names they point at.
    pub(crate) fn new(
        page_path: &str,
        id: &str,
        kind: &str,
        source: Option<String>,
        docs: String,
        decls: Vec<String>,
        pairs: &[String],
    ) -> Self {
        Self {
            page_path: page_path.to_string(),
            id: id.to_string(),
            kind: kind.to_string(),
            source,
            docs,
            decls,
            links: resolve(page_path, pairs),
        }
    }

    /// The import path of the page the object is on.
    pub(crate) fn page_path(&self) -> &str {
        &self.page_path
    }

    /// The heading's id, such as `Client.Fetch`.
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    /// `value` for a value block, otherwise the heading's kind, such as `function`.
    pub(crate) fn kind(&self) -> &str {
        &self.kind
    }

    /// The type a method heading names as its receiver, the id before its first `.`.
    pub(crate) fn owner(&self) -> &str {
        self.id().split('.').next().unwrap_or("")
    }

    /// The paragraphs after the heading or declaration, joined by blank lines.
    pub(crate) fn docs(&self) -> &str {
        &self.docs
    }

    /// Where the heading's source link says the object is defined: the path of a blob link, else
    /// relative to the root of `module`, the directory of the package under the module and the
    /// file the link names.
    /// None for an object without a source link, or a package outside the module.
    pub(crate) fn location(&self, module: &str) -> Option<Location> {
        let source = Source(self.source.as_deref()?);
        let path = self.page_path.as_str();
        let dir = match path.strip_prefix(module)? {
            "" => "",
            rest => rest.strip_prefix('/')?,
        };
        let linked = blob_location(source.0).filter(|found| found.file.ends_with(".go"));
        if linked.is_some() {
            return linked;
        }
        let file = source.file()?;
        let file = match dir {
            "" => file.to_string(),
            dir => format!("{dir}/{file}"),
        };
        Some(Location {
            linked: false,
            file,
            line: source.line(),
        })
    }

    /// The qualified name each link text points at.
    pub(crate) fn links(&self) -> &BTreeMap<String, String> {
        &self.links
    }

    /// The declaration texts, in order.
    fn decls(&self) -> &[String] {
        &self.decls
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
    pub(crate) fn value_docs(&self) -> &str {
        match self.kind() {
            "value" => self.docs(),
            _ => "",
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

/// Resolves `text href` link pairs, as the blocks of a page give them, to the qualified names they
/// point at from the package `page_path`. A pair whose href names no symbol is dropped.
fn resolve(page_path: &str, pairs: &[String]) -> BTreeMap<String, String> {
    let links = pairs.iter().filter_map(|pair| {
        let (text, href) = pair.split_once(' ')?;
        Some((text.to_string(), Block::target(href, page_path)?))
    });
    links.collect()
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

/// The unit tests of this module.
#[cfg(test)]
#[path = "model.test.rs"]
mod tests;
