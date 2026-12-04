//! One YARD class or module page, read into one entry: its members, overview, tags, superclass and
//! mixins. The page's title names the YARD version, and its heading names the class or module it
//! documents. The definition list at the top of the content holds the superclass, the mixins and
//! the file the object is defined in. This file also holds the element reads the other page readers
//! share: the first child with a class, the raw text, and the text that skips marked subtrees.

use super::docstring::{Docstring, tag_list};
use super::member::{Summary, constants, members};
use super::model::{RbSig, Tag};
use crate::base::html::{Entry, Node, Page, collapse_whitespace};
use anyhow::{Result, bail};
use scraper::ElementRef;

/// The page title, which names the YARD version.
const TITLE: &str = "title";
/// The heading that names the class or module the page documents.
const HEADING: &str = "#content h1";
/// The content element that holds the page's members.
const CONTENT: &str = "#content";
/// The subtrees the heading's text leaves out.
const HEADING_SKIPPED: &[&str] = &["note"];
/// The overview docstring, a direct child of the content.
const OVERVIEW: &str = "docstring";
/// The tag section that follows the overview.
const TAGS: &str = "tags";
/// The definition lists of the content, which hold the fields of the page.
const DEFINITION_LIST: &str = "dl";
/// The definition-list label of the superclass.
const SUPERCLASS: &str = "Inherits:";
/// The definition-list label of the file the object is defined in.
const FILE: &str = "Defined in:";
/// The definition-list label of the modules the object extends.
const EXTENDS: &str = "Extends:";
/// The definition-list label of the modules the object includes.
const INCLUDES: &str = "Includes:";
/// The link to another object, which a definition value names its modules by.
const OBJECT_LINK: &str = ".object_link";
/// The superclass name inside its definition value.
const INHERIT_NAME: &str = ".inheritName";

/// Whether a page documents a class or a module.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PageKind {
    /// A class.
    Class,
    /// A module.
    Module,
}

impl PageKind {
    /// The word the entry's kind carries.
    fn word(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::Module => "module",
        }
    }

    /// The kind and the name from a page title such as `Class: Rich`. The name is one word; any
    /// other title names no class or module.
    pub(crate) fn from_title(title: &str) -> Option<(Self, String)> {
        let (kind, name) = if let Some(n) = title.strip_prefix("Class: ") {
            (Self::Class, n)
        } else if let Some(n) = title.strip_prefix("Module: ") {
            (Self::Module, n)
        } else {
            return None;
        };
        let name = name.trim();
        (!name.is_empty() && !name.contains(' ')).then(|| (kind, name.to_string()))
    }
}

/// The YARD version the title names: the word after `YARD ` in `Class: X (YARD 0.9.45)`.
pub(crate) fn yard_version(doc: &Page) -> Result<Option<String>> {
    let title = doc.first_text(TITLE)?;
    Ok(title
        .and_then(|t| t.split("YARD ").nth(1).map(str::to_string))
        .and_then(|v| v.split_whitespace().next().map(str::to_string)))
}

/// The entry of the class or module the page documents, or none for any other page. A page whose
/// heading names a class or module but has no content element is an error.
pub(crate) fn class_entry(doc: &Page) -> Result<Option<Entry<RbSig>>> {
    let heading = doc.select(HEADING)?.into_iter().next().map(Node);
    let Some(heading) = heading else {
        return Ok(None);
    };
    let Some((kind, name)) = PageKind::from_title(&text_skipping(heading, HEADING_SKIPPED)) else {
        return Ok(None);
    };
    let content = doc.select(CONTENT)?.into_iter().next().map(Node);
    let Some(content) = content else {
        bail!("{name}: no content element");
    };
    Ok(Some(page_entry(kind, name, content)))
}

/// The entry of a class or module page: the object with its constants and then its methods and
/// attributes as members, its overview as the docstring, and its superclass and mixins as bases.
fn page_entry(kind: PageKind, name: String, content: Node<'_>) -> Entry<RbSig> {
    let summary = Summary::new(content);
    let consts = constants(content);
    let methods = members(content, &summary);
    let member_entries: Vec<Entry<RbSig>> = consts
        .iter()
        .map(|c| c.entry(&name))
        .chain(methods.iter().flat_map(|m| m.entries(&name)))
        .collect();
    let overview = child(content, OVERVIEW).map(Docstring::new);
    let tags: Vec<Tag> = child(content, TAGS)
        .map(tag_list)
        .unwrap_or_default()
        .into_iter()
        .chain(overview.into_iter().flat_map(|d| d.notes()))
        .collect();
    let superclass = match kind {
        PageKind::Class => field(content, SUPERCLASS).and_then(|dd| dd.inherit_name()),
        PageKind::Module => None,
    };
    let sig = RbSig {
        file: field(content, FILE).and_then(|dd| dd.first_line()),
        tags,
        extends: names(content, EXTENDS),
        inherits: superclass.is_some(),
        ..Default::default()
    };
    Entry {
        docs: overview.and_then(|d| d.text()),
        bases: superclass
            .into_iter()
            .chain(names(content, INCLUDES))
            .collect(),
        members: member_entries,
        ..Entry::new(kind.word(), name, vec![], sig)
    }
}

/// The names listed under the field `label` of the page's definition lists, or none when the page
/// has no such field.
fn names(content: Node<'_>, label: &str) -> Vec<String> {
    field(content, label)
        .map(|dd| dd.names())
        .unwrap_or_default()
}

/// The value of the field `label` in the page's definition lists: the first `dd` after the `dt`
/// that names it.
fn field<'a>(content: Node<'a>, label: &str) -> Option<Field<'a>> {
    content
        .all(DEFINITION_LIST)
        .into_iter()
        .find_map(|dl| field_in(dl, label))
}

/// The value of the field `label` in one definition list: the first `dd` of the term that names it.
fn field_in<'a>(list: Node<'a>, label: &str) -> Option<Field<'a>> {
    list.definitions()
        .into_iter()
        .find(|(term, _)| term.as_str() == label)
        .and_then(|(_, values)| values.first().copied())
        .map(Field)
}

/// A `dd` value: `Inherits:`, `Includes:`, `Defined in:` and the like.
#[derive(Clone, Copy)]
struct Field<'a>(Node<'a>);

impl Field<'_> {
    /// The names listed: its object links, else its comma-separated text.
    fn names(self) -> Vec<String> {
        let links: Vec<String> = self.0.all(OBJECT_LINK).iter().map(|e| e.text()).collect();
        if !links.is_empty() {
            return links;
        }
        self.0
            .text()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    }

    /// The first non-empty line of the value's text. Each run of text is split into lines on its
    /// own, as the page writes them.
    fn first_line(self) -> Option<String> {
        text_pieces(self.0)
            .into_iter()
            .flat_map(str::lines)
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map(String::from)
    }

    /// The superclass the value names, when it names one.
    fn inherit_name(self) -> Option<String> {
        self.0.first(INHERIT_NAME).map(|e| e.text())
    }
}

/// The first element child of the node that has the class.
pub(crate) fn child<'a>(node: Node<'a>, class: &str) -> Option<Node<'a>> {
    node.children().into_iter().find(|c| c.has_class(class))
}

/// The text of the node as written, without collapsing whitespace.
pub(crate) fn raw_text(node: Node<'_>) -> String {
    node.0.text().collect()
}

/// Each run of text inside the node, in document order.
pub(crate) fn text_pieces<'a>(node: Node<'a>) -> Vec<&'a str> {
    node.0.text().collect()
}

/// The text of the node, with the subtrees of elements carrying one of the `skip` classes left
/// out and whitespace collapsed.
pub(crate) fn text_skipping(node: Node<'_>, skip: &[&str]) -> String {
    collapse_whitespace(&raw_skipping(node, skip))
}

/// The text of the node as written, with the subtrees of elements carrying one of the `skip`
/// classes left out.
fn raw_skipping(node: Node<'_>, skip: &[&str]) -> String {
    node.0
        .children()
        .map(|child| match ElementRef::wrap(child) {
            Some(el) => {
                let inner = Node(el);
                if skip.iter().any(|class| inner.has_class(class)) {
                    String::new()
                } else {
                    raw_skipping(inner, skip)
                }
            }
            None => child
                .value()
                .as_text()
                .map(|text| text.to_string())
                .unwrap_or_default(),
        })
        .collect()
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "class_page.test.rs"]
mod tests;
