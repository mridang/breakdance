//! The phpDocumentor `structure.xml`: the document read into an element tree, and the views that
//! give its declarations their PHP meaning. The events of the document are read once, and an
//! element is built from the events between its start and end tags, so no state changes while
//! the tree is read.

use super::doc::Doc;
use super::types::Types;
use crate::model::Location;
use anyhow::{Context, Result, anyhow, bail, ensure};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::collections::BTreeMap;
use std::iter::{repeat, successors};
use std::ops::ControlFlow;

/// One element of the tree: its name, attributes, own text and child elements.
pub(crate) struct Xml {
    /// The tag name.
    name: String,
    /// The attributes, by name.
    attrs: BTreeMap<String, String>,
    /// The element's own text, without the text of its children.
    text: String,
    /// The child elements, in document order.
    children: Vec<Xml>,
}

/// One part of an element's content: a run of text, or a child element.
enum Part {
    /// Text, or a reference that stands for text.
    Text(String),
    /// A child element.
    Child(Xml),
}

impl Xml {
    /// The root of a `structure.xml`, which must be a `project` element.
    pub(crate) fn parse(input: &str) -> Result<Self> {
        let events = Self::events(input)?;
        let parts = Self::parts(&events, 0, events.len())?;
        let root = parts.into_iter().find_map(Part::child);
        let root = root.context("phpdoc: input has no root element")?;
        ensure!(
            root.name == "project",
            "phpdoc: not a phpDocumentor structure.xml (root element is <{}>)",
            root.name
        );
        Ok(root)
    }

    /// The events of the document up to its end. The first read error is the result.
    fn events(input: &str) -> Result<Vec<Event<'static>>> {
        repeat(())
            .scan(Reader::from_str(input), |reader, ()| {
                Some(reader.read_event().map(Event::into_owned))
            })
            .take_while(|event| !matches!(event, Ok(Event::Eof)))
            .map(|event| event.context("phpdoc: input is not well-formed XML"))
            .collect()
    }

    /// The index of the end tag that closes the element whose content starts at `from`, or none
    /// when the document ends first.
    fn end(events: &[Event<'static>], from: usize) -> Option<usize> {
        (from..events.len())
            .try_fold(1usize, |depth, i| match &events[i] {
                Event::Start(_) => ControlFlow::Continue(depth + 1),
                Event::End(_) if depth == 1 => ControlFlow::Break(i),
                Event::End(_) => ControlFlow::Continue(depth - 1),
                _ => ControlFlow::Continue(depth),
            })
            .break_value()
    }

    /// The parts of the content in `events[from..until]`, in order. Comments and declarations
    /// give none.
    fn parts(events: &[Event<'static>], from: usize, until: usize) -> Result<Vec<Part>> {
        let next = |&i: &usize| match events.get(i) {
            Some(Event::Start(_)) => Some(Self::end(events, i + 1).map_or(events.len(), |e| e + 1)),
            _ => Some(i + 1),
        };
        successors(Some(from), next)
            .take_while(|&i| i < until)
            .filter_map(|i| Self::part(&events[..], i).transpose())
            .collect()
    }

    /// The part the event at `i` gives, if any. A reference stands for its character or one of
    /// the five predefined entities; an unknown entity is kept as written.
    fn part(events: &[Event<'static>], i: usize) -> Result<Option<Part>> {
        Ok(match &events[i] {
            Event::Text(t) => Some(Part::Text(t.xml_content(XmlVersion::Implicit1_0)?.into())),
            Event::GeneralRef(r) => Some(Part::Text(match r.resolve_char_ref()? {
                Some(c) => c.to_string(),
                None => match r.decode()?.as_ref() {
                    "lt" => "<".into(),
                    "gt" => ">".into(),
                    "amp" => "&".into(),
                    "quot" => "\"".into(),
                    "apos" => "'".into(),
                    other => format!("&{other};"),
                },
            })),
            Event::Start(_) | Event::Empty(_) => Some(Part::Child(Self::element(events, i)?)),
            _ => None,
        })
    }

    /// The element whose start tag is `events[start]`. An element that is never closed is an
    /// error, named after the innermost such element.
    fn element(events: &[Event<'static>], start: usize) -> Result<Self> {
        let (tag, closed) = match &events[start] {
            Event::Empty(tag) => return Self::open(tag),
            Event::Start(tag) => (tag, Self::end(events, start + 1)),
            _ => bail!("phpdoc: not an element start at event {start}"),
        };
        let head = Self::open(tag)?;
        let parts = Self::parts(events, start + 1, closed.unwrap_or(events.len()))?;
        closed.ok_or_else(|| anyhow!("phpdoc: XML ends inside <{}>", head.name))?;
        let text = parts.iter().filter_map(Part::text).collect();
        let children = parts.into_iter().filter_map(Part::child).collect();
        Ok(Self {
            text,
            children,
            ..head
        })
    }

    /// An element with the name and attributes of a start tag, and no content yet.
    fn open(tag: &BytesStart<'_>) -> Result<Self> {
        let attrs = tag
            .attributes()
            .map(|a| {
                let a = a.context("phpdoc: malformed attribute")?;
                let value = a.normalized_value(XmlVersion::Implicit1_0)?.into_owned();
                Ok((String::from_utf8_lossy(a.key.as_ref()).into_owned(), value))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            name: String::from_utf8_lossy(tag.name().as_ref()).into_owned(),
            attrs,
            text: String::new(),
            children: vec![],
        })
    }

    /// The tag name.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The value of an attribute, empty when it is missing.
    pub(crate) fn attr(&self, key: &str) -> &str {
        self.attrs.get(key).map_or("", String::as_str)
    }

    /// Whether an attribute is the string `true`.
    pub(crate) fn flag(&self, key: &str) -> bool {
        self.attr(key) == "true"
    }

    /// The element's own text, trimmed.
    pub(crate) fn text(&self) -> &str {
        self.text.trim()
    }

    /// The first child element with the given name.
    pub(crate) fn child(&self, name: &str) -> Option<&Xml> {
        self.children.iter().find(|c| c.name == name)
    }

    /// The trimmed text of the first child element with the given name, empty when it is
    /// missing.
    pub(crate) fn child_text(&self, name: &str) -> &str {
        self.child(name).map_or("", Xml::text)
    }

    /// The trimmed text of the first child element with the given name, when it has some.
    pub(crate) fn value(&self, name: &str) -> Option<String> {
        Some(self.child_text(name).to_string()).filter(|v| !v.is_empty())
    }

    /// Every child element with the given name, in order.
    pub(crate) fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Xml> {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The child elements, in order.
    pub(crate) fn children(&self) -> &[Xml] {
        &self.children
    }

    /// The element's docblock: the description, joined after a blank line by the long
    /// description, and each tag with its type, variable and description as the body.
    pub(crate) fn doc(&self) -> Doc {
        let Some(block) = self.child("docblock") else {
            return Doc::default();
        };
        let short = block.child_text("description");
        let long = block.child_text("long-description");
        let description = match long {
            "" => short.to_string(),
            long => format!("{short}\n\n{long}").trim().to_string(),
        };
        let tags = block.all("tag").map(|tag| {
            let parts = ["type", "variable", "description"].map(|key| tag.attr(key));
            let body: Vec<&str> = parts.into_iter().filter(|p| !p.is_empty()).collect();
            (tag.attr("name").to_string(), body.join(" "))
        });
        Doc::new(description, tags)
    }
}

/// A declaration of the project and the path of the file that holds it.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a> {
    /// The path of the file the declaration is in.
    pub(crate) file: &'a str,
    /// The declaration element.
    pub(crate) node: &'a Xml,
}

impl<'a> Declaration<'a> {
    /// Every declaration of the project, in document order.
    pub(crate) fn all(root: &'a Xml) -> Vec<Self> {
        let files = root.all("file");
        let all = files.flat_map(|f| f.children().iter().map(|node| (f.attr("path"), node)));
        all.map(|(file, node)| Self { file, node }).collect()
    }

    /// The tag name, such as `class` or `function`.
    pub(crate) fn kind(&self) -> &'a str {
        self.node.name()
    }

    /// The fully qualified name without its leading `\`: the full name when the element gives
    /// one, and its namespace and name joined otherwise.
    pub(crate) fn full_name(&self) -> String {
        let (ns, name) = (self.node.attr("namespace"), self.node.child_text("name"));
        let full = match self.node.child_text("full_name") {
            "" => format!("{ns}\\{name}"),
            full => full.to_string(),
        };
        full.trim_start_matches('\\').to_string()
    }

    /// The location of an element of the declaration's file: the line its attribute gives, or
    /// zero.
    pub(crate) fn location(&self, node: &Xml) -> Option<Location> {
        Some(Location {
            file: self.file.to_string(),
            line: Some(node.attr("line").parse().unwrap_or(0)),
        })
    }

    /// The short name, the last part of the full name.
    pub(crate) fn short(&self) -> String {
        Types::short(&self.full_name()).to_string()
    }
}

impl Part {
    /// The text of a text part.
    fn text(&self) -> Option<&str> {
        match self {
            Part::Text(text) => Some(text),
            Part::Child(_) => None,
        }
    }

    /// The element of a child part.
    fn child(self) -> Option<Xml> {
        match self {
            Part::Child(child) => Some(child),
            Part::Text(_) => None,
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "xml.test.rs"]
mod tests;
