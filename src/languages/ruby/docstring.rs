//! The documentation of a YARD object as the page writes it: a docstring read as plain text with
//! its notes, and the tag sections that follow it (parameters, returns, raises, see-also and
//! examples).

use super::class_page::{child, raw_text};
use super::model::Tag;
use crate::base::html::{Node, collapse_whitespace};
use scraper::ElementRef;

/// The class of a note inside a docstring, which is left out of the text.
const NOTE: &str = "note";
/// The notes a docstring carries: deprecation, the private API marker and `@note`.
const NOTES: &str = ".note";
/// The class of the inline text a note or a tag item carries.
const INLINE: &str = "inline";
/// The inline text of a note, as a descendant of the note.
const NOTE_INLINE: &str = ".inline";
/// The name of a tag item.
const NAME: &str = "name";
/// The types a tag item lists, each a `tt` inside its `type`.
const TYPE_NAMES: &str = ".type tt";
/// A code block, which keeps its line breaks.
const CODE: &str = "pre";
/// A line break, read as a space.
const BREAK: &str = "br";
/// The tag section that lists examples.
const EXAMPLES: &str = "examples";
/// The tag sections a list item can belong to.
const SECTIONS: [&str; 4] = ["param", "return", "raise", "see"];

/// A `div.docstring`: the text of an object's documentation.
#[derive(Clone, Copy)]
pub(crate) struct Docstring<'a>(Node<'a>);

impl<'a> Docstring<'a> {
    /// Wraps a docstring element.
    pub(crate) fn new(doc: Node<'a>) -> Self {
        Self(doc)
    }

    /// The docstring as plain text. Notes are left out; paragraphs are separated by blank lines and
    /// code blocks keep their line breaks.
    pub(crate) fn text(self) -> Option<String> {
        let done = paragraphs(&pieces(self.0));
        (!done.is_empty()).then(|| done.join("\n\n"))
    }

    /// The notes the docstring carries: deprecation, the private API marker and `@note`.
    pub(crate) fn notes(self) -> Vec<Tag> {
        self.0.all(NOTES).into_iter().filter_map(note_tag).collect()
    }
}

/// One piece of a docstring as it is read: a run of text, or the end of a block. A block ends the
/// paragraph before it; a code block also carries its text, which is kept as written.
enum Piece {
    /// A run of text, as written.
    Text(String),
    /// The end of a block, with the code block it holds when it is one.
    End(Option<String>),
}

/// The pieces of an element's children, in document order. Notes are skipped, paragraphs and lists
/// are blocks, line breaks are spaces, and any other element is read through.
fn pieces(el: Node<'_>) -> Vec<Piece> {
    el.0.children()
        .flat_map(|child| match ElementRef::wrap(child) {
            Some(e) => element_pieces(Node(e)),
            None => child
                .value()
                .as_text()
                .map(|text| vec![Piece::Text(text.to_string())])
                .unwrap_or_default(),
        })
        .collect()
}

/// The pieces one element contributes: none for a note, its code block for a `pre`, the ends of a
/// block around its pieces for a block element, and its own pieces otherwise.
fn element_pieces(e: Node<'_>) -> Vec<Piece> {
    if e.has_class(NOTE) {
        return vec![];
    }
    match e.tag() {
        CODE => vec![Piece::End(code_block(e))],
        "p" | "div" | "ul" | "ol" | "li" | "table" => [Piece::End(None)]
            .into_iter()
            .chain(pieces(e))
            .chain([Piece::End(None)])
            .collect(),
        BREAK => vec![Piece::Text(" ".into())],
        _ => pieces(e),
    }
}

/// The text of a code block: its lines as written, without the blank lines around them, or none
/// when it is empty.
fn code_block(pre: Node<'_>) -> Option<String> {
    let code = raw_text(pre);
    let code = code.trim_matches('\n').trim_end();
    (!code.is_empty()).then(|| code.to_string())
}

/// The paragraphs of a docstring: each run of text between block ends, collapsed to one line, then
/// each code block as it is written. A run with no text is no paragraph.
fn paragraphs(pieces: &[Piece]) -> Vec<String> {
    pieces
        .split_inclusive(|p| matches!(p, Piece::End(_)))
        .flat_map(|run| match run.split_last() {
            Some((Piece::End(code), before)) => paragraph(before)
                .into_iter()
                .chain(code.clone())
                .collect::<Vec<String>>(),
            _ => paragraph(run).into_iter().collect(),
        })
        .collect()
}

/// The text of a run of pieces, collapsed to one line, or none when it has no text.
fn paragraph(run: &[Piece]) -> Option<String> {
    let text: String = run
        .iter()
        .filter_map(|p| match p {
            Piece::Text(t) => Some(t.as_str()),
            Piece::End(_) => None,
        })
        .collect();
    let line = collapse_whitespace(&text);
    (!line.is_empty()).then_some(line)
}

/// The tag a `.note` element stands for: `deprecated` with its text, `api` for a private note, or
/// `note` with its text. Any other note is none.
fn note_tag(note: Node<'_>) -> Option<Tag> {
    let inline = || {
        note.first(NOTE_INLINE)
            .map(|e| e.text())
            .filter(|s| !s.is_empty())
    };
    if note.has_class("deprecated") {
        Some(Tag {
            tag: Some("deprecated".into()),
            text: inline(),
            ..Default::default()
        })
    } else if note.has_class("private") {
        Some(Tag {
            tag: Some("api".into()),
            text: Some("private".into()),
            ..Default::default()
        })
    } else if note.has_class("notetag") {
        Some(Tag {
            tag: Some("note".into()),
            text: inline(),
            ..Default::default()
        })
    } else {
        None
    }
}

/// Every tag in a `div.tags` element's section list, in document order. An examples section gives
/// one tag per code block; a list section gives one tag per item of a known kind.
pub(crate) fn tag_list(tags: Node<'_>) -> Vec<Tag> {
    tags.children()
        .into_iter()
        .flat_map(|section| {
            if section.has_class(EXAMPLES) {
                section
                    .all(CODE)
                    .into_iter()
                    .map(example_tag)
                    .collect::<Vec<Tag>>()
            } else {
                match (
                    SECTIONS.into_iter().find(|t| section.has_class(t)),
                    section.tag(),
                ) {
                    (Some(kind), "ul") => section
                        .children()
                        .into_iter()
                        .map(|li| tag_item(kind, li))
                        .collect(),
                    _ => vec![],
                }
            }
        })
        .collect()
}

/// One `@example` code block, its text trimmed and kept as written.
fn example_tag(pre: Node<'_>) -> Tag {
    Tag {
        tag: Some("example".into()),
        text: Some(raw_text(pre).trim().to_string()),
        ..Default::default()
    }
}

/// One item of a tag section, under the tag `kind` (`param`, `return`, `raise` or `see`). A `see`
/// item's text is the whole item; any other item's text is its inline description.
fn tag_item(kind: &'static str, li: Node<'_>) -> Tag {
    let types: Vec<String> = li.all(TYPE_NAMES).iter().map(|e| e.text()).collect();
    let description = if kind == "see" {
        Some(li.text())
    } else {
        child(li, INLINE).map(|e| e.text())
    };
    Tag {
        tag: Some(kind.into()),
        name: child(li, NAME).map(|e| e.text()),
        types: (!types.is_empty()).then_some(types),
        text: description.filter(|s| !s.is_empty()),
    }
}
