//! The phpDocumentor `structure.xml` tree: the document read into elements. The events of the
//! document are read once, then the elements are built from them. An element is built from the
//! events between its start and end tags, and its children are found by walking those events, so
//! no state is changed while the tree is read.

use anyhow::{Context, Result, anyhow, bail};
use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesRef, BytesStart, Event};
use std::collections::BTreeMap;
use std::iter;
use std::ops::ControlFlow;

/// One element of the `structure.xml` tree: its name, attributes, text and the child elements it
/// holds. Only what the readers use is kept.
pub(crate) struct XmlNode {
    /// The tag name.
    name: String,
    /// The attributes, by name.
    attrs: BTreeMap<String, String>,
    /// The text of the element, its own text only, without the text of its children.
    text: String,
    /// The child elements, in document order.
    children: Vec<XmlNode>,
}

impl XmlNode {
    /// An element with the tag name and attributes of a start tag and no content yet.
    fn open(tag: &BytesStart<'_>) -> Result<Self> {
        let attrs = tag
            .attributes()
            .map(|a| {
                let a = a.context("phpdoc: malformed attribute")?;
                let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
                let value = a.normalized_value(XmlVersion::Implicit1_0)?.into_owned();
                Ok((key, value))
            })
            .collect::<Result<BTreeMap<String, String>>>()?;
        Ok(Self {
            name: String::from_utf8_lossy(tag.name().as_ref()).into_owned(),
            attrs,
            text: String::new(),
            children: vec![],
        })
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
    pub(crate) fn children(&self) -> &[XmlNode] {
        &self.children
    }

    /// The first child element with the given name, if any.
    pub(crate) fn child(&self, name: &str) -> Option<&XmlNode> {
        self.children.iter().find(|c| c.name == name)
    }

    /// The trimmed text of the first child element with the given name, or the empty string.
    pub(crate) fn child_text(&self, name: &str) -> String {
        self.child(name)
            .map(|c| c.trimmed_text().to_string())
            .unwrap_or_default()
    }

    /// Every child element with the given name, in document order.
    pub(crate) fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a XmlNode> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// Where the element sits: its file and the line from its `line` attribute. The line is zero
    /// when the attribute is missing or not a number.
    pub(crate) fn location(&self, file: &str) -> Option<crate::model::Location> {
        Some(crate::model::Location {
            file: file.to_string(),
            line: self.attr("line").parse().unwrap_or(0),
        })
    }
}

/// The events of the document, read to the end. The first read error ends the list with that error.
fn read_events(input: &str) -> Result<Vec<Event<'static>>> {
    iter::repeat(())
        .scan(Reader::from_str(input), |reader, ()| {
            Some(
                reader
                    .read_event()
                    .context("phpdoc: input is not well-formed XML")
                    .map(Event::into_owned),
            )
        })
        .map_while(|event| match event {
            Ok(Event::Eof) => None,
            other => Some(other),
        })
        .collect()
}

/// One part of an element's content: a run of text, or a child element.
enum Part {
    /// Text, or a reference that stands for text.
    Text(String),
    /// A child element.
    Child(XmlNode),
}

/// The index of the end tag that closes the element whose content starts at `from`. `None` when
/// the document ends before the element is closed.
fn end_of(events: &[Event<'static>], from: usize) -> Option<usize> {
    (from..events.len())
        .try_fold(1usize, |depth, i| match &events[i] {
            Event::Start(_) => ControlFlow::Continue(depth + 1),
            Event::End(_) if depth == 1 => ControlFlow::Break(i),
            Event::End(_) => ControlFlow::Continue(depth - 1),
            _ => ControlFlow::Continue(depth),
        })
        .break_value()
}

/// The index of the event after the item that starts at `i`: after a whole element when `i` starts
/// one, and after the event otherwise. An element that is never closed runs to the end.
fn next_item(events: &[Event<'static>], i: usize) -> usize {
    match events.get(i) {
        Some(Event::Start(_)) => end_of(events, i + 1).map_or(events.len(), |end| end + 1),
        _ => i + 1,
    }
}

/// The parts of the content in `events[from..until]`, in document order. Events that carry neither
/// text nor an element (comments, declarations) give no part.
fn parts(events: &[Event<'static>], from: usize, until: usize) -> Result<Vec<Part>> {
    iter::successors(Some(from), |&i| Some(next_item(events, i)))
        .take_while(|&i| i < until)
        .filter_map(|i| part(events, i).transpose())
        .collect()
}

/// The part that the event at `i` gives, when it gives one.
fn part(events: &[Event<'static>], i: usize) -> Result<Option<Part>> {
    match &events[i] {
        Event::Text(t) => Ok(Some(Part::Text(
            t.xml_content(XmlVersion::Implicit1_0)?.into_owned(),
        ))),
        Event::GeneralRef(r) => Ok(Some(Part::Text(reference_text(r)?))),
        Event::Start(_) | Event::Empty(_) => Ok(Some(Part::Child(element(events, i)?))),
        _ => Ok(None),
    }
}

/// The text a general reference stands for: a character reference, or one of the five predefined
/// entities. An unknown entity name is kept as written.
fn reference_text(reference: &BytesRef<'_>) -> Result<String> {
    Ok(match reference.resolve_char_ref()? {
        Some(c) => c.to_string(),
        None => match reference.decode()?.as_ref() {
            "lt" => "<".into(),
            "gt" => ">".into(),
            "amp" => "&".into(),
            "quot" => "\"".into(),
            "apos" => "'".into(),
            other => format!("&{other};"),
        },
    })
}

/// The element whose start tag is `events[start]`, with its text and children. An element that is
/// never closed is an error, named after the innermost such element.
fn element(events: &[Event<'static>], start: usize) -> Result<XmlNode> {
    match &events[start] {
        Event::Empty(tag) => XmlNode::open(tag),
        Event::Start(tag) => {
            let head = XmlNode::open(tag)?;
            let end = end_of(events, start + 1);
            let content = parts(events, start + 1, end.unwrap_or(events.len()))?;
            end.ok_or_else(|| anyhow!("phpdoc: XML ends inside <{}>", head.name))?;
            Ok(XmlNode {
                text: content
                    .iter()
                    .filter_map(|p| match p {
                        Part::Text(t) => Some(t.as_str()),
                        Part::Child(_) => None,
                    })
                    .collect(),
                children: content
                    .into_iter()
                    .filter_map(|p| match p {
                        Part::Child(c) => Some(c),
                        Part::Text(_) => None,
                    })
                    .collect(),
                ..head
            })
        }
        _ => bail!("phpdoc: not an element start at event {start}"),
    }
}

/// Parses a phpDocumentor `structure.xml` into its root element, which must be `project`.
pub(crate) fn parse(input: &str) -> Result<XmlNode> {
    let events = read_events(input)?;
    let top = parts(&events, 0, events.len())?;
    let root = top
        .into_iter()
        .find_map(|p| match p {
            Part::Child(c) => Some(c),
            Part::Text(_) => None,
        })
        .context("phpdoc: input has no root element")?;
    if root.name() != "project" {
        bail!(
            "phpdoc: not a phpDocumentor structure.xml (root element is <{}>)",
            root.name()
        );
    }
    Ok(root)
}
