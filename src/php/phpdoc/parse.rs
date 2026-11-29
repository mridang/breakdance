//! The XML reader of the phpDocumentor input: reads a whole document into the element tree.

use crate::php::phpdoc::tree::*;
use anyhow::Context;
use anyhow::{Result, bail};
use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::events::Event;

/// Build the element tree. The document node is the bottom of the stack and is never popped.
pub(crate) fn parse_tree(input: &str) -> Result<Node> {
    let mut reader = Reader::from_str(input);
    let mut stack = vec![Node::default()];
    loop {
        match reader
            .read_event()
            .context("phpdoc: input is not well-formed XML")?
        {
            Event::Start(e) => stack.push(start_node(&e)?),
            Event::Empty(e) => {
                let n = start_node(&e)?;
                open(&mut stack).children.push(n);
            }
            Event::End(_) => {
                if stack.len() < 2 {
                    bail!("phpdoc: XML has a closing tag without an opening tag");
                }
                let n = stack.pop().expect("checked above");
                open(&mut stack).children.push(n);
            }
            Event::Text(t) => {
                let s = t.xml_content(XmlVersion::Implicit1_0)?;
                open(&mut stack).text.push_str(&s);
            }
            Event::GeneralRef(r) => {
                let text = match r.resolve_char_ref()? {
                    Some(c) => c.to_string(),
                    None => match r.decode()?.as_ref() {
                        "lt" => "<".into(),
                        "gt" => ">".into(),
                        "amp" => "&".into(),
                        "quot" => "\"".into(),
                        "apos" => "'".into(),
                        other => format!("&{other};"),
                    },
                };
                open(&mut stack).text.push_str(&text);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if stack.len() != 1 {
        let open_name = stack.last().map_or("", |n| n.name.as_str());
        bail!("phpdoc: XML ends inside <{open_name}>");
    }
    let document = stack.pop().expect("one node left");
    let root = document
        .children
        .into_iter()
        .next()
        .context("phpdoc: input has no root element")?;
    if root.name != "project" {
        bail!(
            "phpdoc: not a phpDocumentor structure.xml (root element is <{}>)",
            root.name
        );
    }
    Ok(root)
}
