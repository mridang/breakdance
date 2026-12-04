//! A docstring of a YARD page, read as plain text, and the notes it carries.

use super::child::Child;
use super::element::Element;
use super::note::Note;
use crate::base::html::collapse_whitespace;
use crate::languages::ruby::dump::Tag;

/// A `div.docstring`: the text of an object's documentation.
#[derive(Clone, Copy)]
pub(crate) struct Docstring<'a>(Element<'a>);

impl<'a> Docstring<'a> {
    const NOTE: &'static str = ".note";

    /// Wraps a docstring element.
    pub(crate) fn new(doc: Element<'a>) -> Self {
        Self(doc)
    }

    /// The docstring as plain text. Notes are left out; paragraphs are separated by blank lines and
    /// code blocks keep their line breaks.
    pub(crate) fn text(&self) -> Option<String> {
        let mut flow = Paragraphs::default();
        flow.flow(self.0);
        flow.flush();
        (!flow.done.is_empty()).then(|| flow.done.join("\n\n"))
    }

    /// The notes the docstring carries: deprecation, the private API marker and `@note`.
    pub(crate) fn notes(&self) -> Vec<Tag> {
        self.0
            .all(Self::NOTE)
            .into_iter()
            .filter_map(|n| Note::new(n).tag())
            .collect()
    }
}

/// The paragraphs of a docstring as they are read: finished ones, and the text of the one being
/// built.
#[derive(Default)]
struct Paragraphs {
    done: Vec<String>,
    cur: String,
}

impl Paragraphs {
    /// Ends the paragraph being built, keeping it when it has any text.
    fn flush(&mut self) {
        let t = collapse_whitespace(&self.cur);
        if !t.is_empty() {
            self.done.push(t);
        }
        self.cur.clear();
    }

    /// Reads the children of `el` into paragraphs. Blocks end the paragraph before and after them,
    /// code blocks are kept as written, and notes are skipped.
    fn flow(&mut self, el: Element<'_>) {
        for child in el.content() {
            match child {
                Child::Text(text) => self.cur.push_str(text),
                Child::Element(e) if e.has_class("note") => {}
                Child::Element(e) => match e.tag() {
                    "pre" => {
                        self.flush();
                        let code = e.raw_text();
                        let code = code.trim_matches('\n').trim_end();
                        if !code.is_empty() {
                            self.done.push(code.to_string());
                        }
                    }
                    "p" | "div" | "ul" | "ol" | "li" | "table" => {
                        self.flush();
                        self.flow(e);
                        self.flush();
                    }
                    "br" => self.cur.push(' '),
                    _ => self.flow(e),
                },
            }
        }
    }
}
