//! The element tree of a phpDocumentor XML file: each element's name, attributes and children.

use anyhow::Context;
use anyhow::Result;
use quick_xml::XmlVersion;
use quick_xml::events::BytesStart;
use std::collections::BTreeMap;

/// A parsed XML element. Only what the adapter reads is kept.
#[derive(Default)]
pub(crate) struct Node {
    pub(crate) name: String,
    pub(crate) attrs: BTreeMap<String, String>,
    pub(crate) text: String,
    pub(crate) children: Vec<Node>,
}

impl Node {
    /// The value of an attribute of the element, or the empty string when it is missing.
    pub(crate) fn attr(&self, key: &str) -> &str {
        self.attrs.get(key).map_or("", String::as_str)
    }

    /// Whether an attribute of the element is the string `true`.
    pub(crate) fn flag(&self, key: &str) -> bool {
        self.attr(key) == "true"
    }

    /// The first child element with the given name, if any.
    pub(crate) fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }

    /// The trimmed text of the first child element with the given name, or the empty string.
    pub(crate) fn child_text(&self, name: &str) -> String {
        self.child(name)
            .map(|c| c.text.trim().to_string())
            .unwrap_or_default()
    }

    /// Every child element with the given name, in document order.
    pub(crate) fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The source line from the `line` attribute, zero when it is missing or not a number.
    pub(crate) fn line(&self) -> u32 {
        self.attr("line").parse().unwrap_or(0)
    }
}

/// Reads the tag name and the attributes of a start tag into an element with no children yet.
pub(crate) fn start_node(e: &BytesStart) -> Result<Node> {
    let mut node = Node {
        name: String::from_utf8_lossy(e.name().as_ref()).into_owned(),
        ..Node::default()
    };
    for a in e.attributes() {
        let a = a.context("phpdoc: malformed attribute")?;
        let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
        let value = a.normalized_value(XmlVersion::Implicit1_0)?.into_owned();
        node.attrs.insert(key, value);
    }
    Ok(node)
}

/// The element at the top of the stack; the document node at the bottom is never popped.
pub(crate) fn open(stack: &mut [Node]) -> &mut Node {
    stack.last_mut().expect("the document node is never popped")
}
