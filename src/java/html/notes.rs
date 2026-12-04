//! A `dl.notes` list: the parameters, type parameters, throws, returns, since and default notes.

use super::docs::Docs;
use super::node::Node;
use super::type_text::TypeText;
use crate::base::html::collapse_whitespace;

/// One definition list of notes. Each `dt` labels the `dd` entries that follow it.
#[derive(Clone, Copy)]
pub(crate) struct Notes<'a>(Node<'a>);

impl<'a> Notes<'a> {
    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// Adds the notes to the docs: each labelled entry becomes a tag line, and `Default:` sets the
    /// default value.
    pub(crate) fn apply(self, docs: &mut Docs) {
        let mut label = String::new();
        for child in self.0.children() {
            match child.tag() {
                "dt" => label = child.text(),
                "dd" => {
                    let body = TypeText::normalize(&child.qualified_text());
                    let (name, desc) = match body.split_once(" - ") {
                        Some((n, d)) => (n.to_string(), d.to_string()),
                        None => (body.clone(), String::new()),
                    };
                    let line = match label.as_str() {
                        "Parameters:" => format!("@param {name} {desc}"),
                        "Type Parameters:" => format!("@param <{name}> {desc}"),
                        "Throws:" => format!("@throws {name} {desc}"),
                        "Returns:" => format!("@return {body}"),
                        "Since:" => format!("@since {body}"),
                        "Default:" => {
                            docs.default = Some(collapse_whitespace(&child.qualified_text()));
                            continue;
                        }
                        _ => continue,
                    };
                    docs.notes.push(line.trim_end().to_string());
                }
                _ => {}
            }
        }
    }
}
