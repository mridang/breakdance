//! One element of the phpDocumentor `structure.xml` tree: its name, attributes, text and the child
//! elements it holds. The readers in this module wrap an element and read what they need from it.

use crate::model::Location;
use anyhow::{Context, Result};
use quick_xml::XmlVersion;
use quick_xml::events::BytesStart;
use std::collections::BTreeMap;

/// A parsed XML element. Only what the readers use is kept.
#[derive(Default)]
pub(crate) struct Element {
    name: String,
    attrs: BTreeMap<String, String>,
    text: String,
    children: Vec<Element>,
}

impl Element {
    /// An element with the tag name and attributes of a start tag and no children yet.
    pub(crate) fn open(tag: &BytesStart) -> Result<Self> {
        let mut element = Self {
            name: String::from_utf8_lossy(tag.name().as_ref()).into_owned(),
            ..Self::default()
        };
        for a in tag.attributes() {
            let a = a.context("phpdoc: malformed attribute")?;
            let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
            let value = a.normalized_value(XmlVersion::Implicit1_0)?.into_owned();
            element.attrs.insert(key, value);
        }
        Ok(element)
    }

    pub(crate) fn push_child(&mut self, child: Element) {
        self.children.push(child);
    }

    pub(crate) fn push_text(&mut self, text: &str) {
        self.text.push_str(text);
    }

    /// The first child element, consuming this element. The document node has the root as its
    /// only child.
    pub(crate) fn into_first_child(self) -> Option<Element> {
        self.children.into_iter().next()
    }

    /// The tag name of the element.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The value of an attribute of the element, or the empty string when it is missing.
    pub(crate) fn attr(&self, key: &str) -> &str {
        self.attrs.get(key).map_or("", String::as_str)
    }

    /// Whether an attribute of the element is the string `true`.
    pub(crate) fn flag(&self, key: &str) -> bool {
        self.attr(key) == "true"
    }

    /// The text of the element, with its surrounding whitespace removed.
    pub(crate) fn trimmed_text(&self) -> &str {
        self.text.trim()
    }

    /// The child elements, in document order.
    pub(crate) fn children(&self) -> &[Element] {
        &self.children
    }

    /// The first child element with the given name, if any.
    pub(crate) fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }

    /// The trimmed text of the first child element with the given name, or the empty string.
    pub(crate) fn child_text(&self, name: &str) -> String {
        self.child(name)
            .map(|c| c.trimmed_text().to_string())
            .unwrap_or_default()
    }

    /// Every child element with the given name, in document order.
    pub(crate) fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// Where the element sits: its file and the line from its `line` attribute. The line is zero
    /// when the attribute is missing or not a number.
    pub(crate) fn location(&self, file: &str) -> Option<Location> {
        Some(Location {
            file: file.to_string(),
            line: self.attr("line").parse().unwrap_or(0),
        })
    }
}
