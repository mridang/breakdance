//! The document of a phpDocumentor `structure.xml`: the element tree read from the whole input.

use super::element::Element;
use super::element_stack::ElementStack;
use super::project::Project;
use super::reference::Reference;
use anyhow::{Context, Result, bail};
use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::Event;

/// A parsed `structure.xml`, held by its `project` root element.
pub(crate) struct Document {
    root: Element,
}

impl Document {
    /// Reads the whole input into its element tree. The root must be a `project` element.
    pub(crate) fn parse(input: &str) -> Result<Self> {
        let mut reader = Reader::from_str(input);
        let mut stack = ElementStack::new();
        loop {
            match reader
                .read_event()
                .context("phpdoc: input is not well-formed XML")?
            {
                Event::Start(e) => stack.open(Element::open(&e)?),
                Event::Empty(e) => stack.top().push_child(Element::open(&e)?),
                Event::End(_) => stack.close()?,
                Event::Text(t) => stack
                    .top()
                    .push_text(&t.xml_content(XmlVersion::Implicit1_0)?),
                Event::GeneralRef(r) => stack.top().push_text(&Reference::new(r).text()?),
                Event::Eof => break,
                _ => {}
            }
        }
        let document = stack.finish()?;
        let root = document
            .into_first_child()
            .context("phpdoc: input has no root element")?;
        if root.name() != "project" {
            bail!(
                "phpdoc: not a phpDocumentor structure.xml (root element is <{}>)",
                root.name()
            );
        }
        Ok(Self { root })
    }

    /// The project the document describes.
    pub(crate) fn project(&self) -> Project<'_> {
        Project::new(&self.root)
    }
}
