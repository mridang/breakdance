//! Reads a docstring as plain text: skipped elements are dropped, raw elements keep their text as
//! written, and block elements each become a paragraph of their own.

use super::node::{Node, parse};
use super::text::collapse_whitespace;
use scraper::{ElementRef, Selector};

/// How a language's docstrings are read. Each list holds CSS selectors, matched against the
/// elements of the docstring.
pub struct Docs {
    /// Elements dropped together with their text.
    pub skip: &'static [&'static str],
    /// Elements whose text is kept exactly as the markup holds it.
    pub raw: &'static [&'static str],
    /// Elements that start and end a paragraph, so a blank line separates them from their
    /// neighbours.
    pub blocks: &'static [&'static str],
}

/// The selectors of a `Docs`, parsed once for one read.
struct Matchers {
    skip: Vec<Selector>,
    raw: Vec<Selector>,
    blocks: Vec<Selector>,
}

/// One piece of a docstring before its whitespace is settled.
enum Piece {
    /// Text from the markup, collapsed when it is read.
    Text(String),
    /// Text kept as the markup holds it.
    Raw(String),
    /// A block element and the pieces inside it.
    Block(Vec<Piece>),
}

impl Docs {
    /// The text under the node, as the docstring reads it: paragraphs separated by a blank line,
    /// whitespace collapsed outside raw elements, and the whole trimmed. The node itself is not
    /// matched against the lists; only its descendants are.
    pub fn read(&self, node: Node<'_>) -> String {
        let matchers = Matchers {
            skip: parse_all(self.skip),
            raw: parse_all(self.raw),
            blocks: parse_all(self.blocks),
        };
        assemble(&children(node.0, &matchers))
    }
}

/// Parses each selector of one list.
fn parse_all(css: &[&str]) -> Vec<Selector> {
    css.iter().map(|c| parse(c)).collect()
}

/// Reports whether the element matches any selector of the list.
fn matches_any(selectors: &[Selector], el: ElementRef<'_>) -> bool {
    selectors.iter().any(|s| s.matches(&el))
}

/// The pieces of the children of an element, in order.
fn children(el: ElementRef<'_>, m: &Matchers) -> Vec<Piece> {
    el.children()
        .flat_map(|child| match ElementRef::wrap(child) {
            Some(inner) => element(inner, m),
            None => child
                .value()
                .as_text()
                .map(|t| Piece::Text(t.to_string()))
                .into_iter()
                .collect(),
        })
        .collect()
}

/// The pieces an element contributes: none when skipped, its text when raw, a block when it is a
/// block, and its children otherwise.
fn element(el: ElementRef<'_>, m: &Matchers) -> Vec<Piece> {
    if matches_any(&m.skip, el) {
        vec![]
    } else if matches_any(&m.raw, el) {
        vec![Piece::Raw(el.text().collect())]
    } else if matches_any(&m.blocks, el) {
        vec![Piece::Block(children(el, m))]
    } else {
        children(el, m)
    }
}

/// The docstring the pieces make: its paragraphs joined by blank lines, leaving out empty ones.
fn assemble(pieces: &[Piece]) -> String {
    paragraphs(pieces)
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The paragraphs of the pieces. A run of inline pieces is one paragraph, and each block is one
/// paragraph of its own.
fn paragraphs(pieces: &[Piece]) -> Vec<String> {
    pieces
        .chunk_by(|a, b| is_block(a) == is_block(b))
        .flat_map(|run| match run {
            [Piece::Block(_), ..] => run
                .iter()
                .map(|piece| match piece {
                    Piece::Block(inner) => assemble(inner),
                    _ => String::new(),
                })
                .collect(),
            _ => vec![inline(run)],
        })
        .collect()
}

/// Reports whether the piece is a block.
fn is_block(piece: &Piece) -> bool {
    matches!(piece, Piece::Block(_))
}

/// The text of a run of inline pieces, with its whitespace settled and its ends trimmed.
fn inline(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .map(|piece| match piece {
            Piece::Text(text) => squash(text),
            Piece::Raw(text) => text.clone(),
            Piece::Block(_) => String::new(),
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Collapses each run of whitespace to one space. A space stays at either end when the text had
/// one there, so words either side of an inline element keep their separation.
fn squash(text: &str) -> String {
    let body = collapse_whitespace(text);
    if body.is_empty() {
        return if text.is_empty() {
            String::new()
        } else {
            " ".to_string()
        };
    }
    let lead = if text.starts_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    let trail = if text.ends_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    format!("{lead}{body}{trail}")
}

#[cfg(test)]
#[path = "docs.test.rs"]
mod tests;
