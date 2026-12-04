//! What a declaration's own section says: its deprecation, description and notes.

use super::block::block_text;
use super::text::{qtext, sel, ty_text};
use crate::base::html::{Source, collapse_whitespace};
use scraper::ElementRef;

/// What a declaration's own section says: deprecation, description and notes.
pub(crate) struct Docs {
    pub(crate) deprecated: bool,
    pub(crate) message: Option<String>,
    pub(crate) text: Option<String>,
    pub(crate) notes: Vec<String>,
    pub(crate) default: Option<String>,
}

/// Reads the deprecation, description and notes of a declaration's section. Members keep the
/// deprecation in `div.deprecation-block`; types and summaries keep it in `div.block`.
pub(crate) fn docs_of(scope: ElementRef) -> Docs {
    let mut docs = Docs {
        deprecated: false,
        message: None,
        text: None,
        notes: Vec::new(),
        default: None,
    };
    for block in scope.select(&sel("div.block, div.deprecation-block")) {
        match block.select(&sel("span.deprecated-label")).next() {
            Some(label) => {
                docs.deprecated = true;
                let whole = collapse_whitespace(&block_text(block));
                let label = Source::Text.read(label);
                let msg = whole.strip_prefix(label.as_str()).unwrap_or(&whole);
                docs.message = Some(msg.trim().to_string());
            }
            None if docs.text.is_none() => docs.text = Some(block_text(block)),
            None => {}
        }
    }
    for dl in scope.select(&sel("dl.notes")) {
        let mut label = String::new();
        for child in dl.children().filter_map(ElementRef::wrap) {
            match child.value().name() {
                "dt" => label = Source::Text.read(child),
                "dd" => {
                    let body = ty_text(&qtext(child));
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
                            docs.default = Some(collapse_whitespace(&qtext(child)));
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
    docs
}
