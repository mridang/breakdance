//! The docstring of a YARD page as plain text, and the notes (deprecation, private API, `@note`) it
//! carries.

use super::helpers::sel;
use crate::base::html::{Source, collapse_whitespace, has_class};
use crate::ruby::dump::Tag;
use scraper::{ElementRef, node::Node};

/// The docstring as plain text. Notes are left out (see [`notes`]); paragraphs are separated
/// by blank lines and code blocks keep their line breaks.
pub(crate) fn doc_text(e: ElementRef) -> Option<String> {
    pub(crate) fn flush(paras: &mut Vec<String>, cur: &mut String) {
        let t = collapse_whitespace(cur);
        if !t.is_empty() {
            paras.push(t);
        }
        cur.clear();
    }
    pub(crate) fn flow(e: ElementRef, paras: &mut Vec<String>, cur: &mut String) {
        for c in e.children() {
            match c.value() {
                Node::Text(t) => cur.push_str(t),
                Node::Element(_) => {
                    let Some(el) = ElementRef::wrap(c) else {
                        continue;
                    };
                    if has_class(&el, "note") {
                        continue;
                    }
                    match el.value().name() {
                        "pre" => {
                            flush(paras, cur);
                            let code = el.text().collect::<String>();
                            let code = code.trim_matches('\n').trim_end();
                            if !code.is_empty() {
                                paras.push(code.to_string());
                            }
                        }
                        "p" | "div" | "ul" | "ol" | "li" | "table" => {
                            flush(paras, cur);
                            flow(el, paras, cur);
                            flush(paras, cur);
                        }
                        "br" => cur.push(' '),
                        _ => flow(el, paras, cur),
                    }
                }
                _ => {}
            }
        }
    }
    let mut paras = vec![];
    let mut cur = String::new();
    flow(e, &mut paras, &mut cur);
    flush(&mut paras, &mut cur);
    (!paras.is_empty()).then(|| paras.join("\n\n"))
}

/// Tags that YARD shows as notes in a docstring: deprecation, the private API marker, `@note`.
pub(crate) fn notes(doc: ElementRef) -> Vec<Tag> {
    let inline = |n: ElementRef| {
        n.select(&sel(".inline"))
            .next()
            .map(|e| Source::Text.read(e))
            .filter(|s| !s.is_empty())
    };
    let mut out = vec![];
    for n in doc.select(&sel(".note")) {
        if has_class(&n, "deprecated") {
            out.push(Tag {
                tag: Some("deprecated".into()),
                text: inline(n),
                ..Default::default()
            });
        } else if has_class(&n, "private") {
            out.push(Tag {
                tag: Some("api".into()),
                text: Some("private".into()),
                ..Default::default()
            });
        } else if has_class(&n, "notetag") {
            out.push(Tag {
                tag: Some("note".into()),
                text: inline(n),
                ..Default::default()
            });
        }
    }
    out
}
