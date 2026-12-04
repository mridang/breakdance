//! A type fragment of a rendered signature: the text of a type, read as the native type it names.

use super::element::Element;
use crate::languages::php::input::Ty;
use scraper::{ElementRef, Node};

/// One type fragment of a signature, such as a response type or an argument type.
pub(crate) struct TypeText<'a>(Element<'a>);

impl<'a> TypeText<'a> {
    pub(crate) fn new(element: Element<'a>) -> Self {
        Self(element)
    }

    /// The text of the fragment. A `<abbr title="\Ns\C">` gives the FQCN, not its label, and a
    /// nested element is read the same way.
    pub(crate) fn text(&self) -> String {
        let mut out = String::new();
        for child in self.0.node().children() {
            match child.value() {
                Node::Text(t) => out.push_str(t),
                Node::Element(el) if el.name() == "abbr" && el.attr("title").is_some() => {
                    out.push_str(el.attr("title").unwrap_or_default());
                }
                Node::Element(_) => {
                    if let Some(inner) = ElementRef::wrap(child) {
                        out.push_str(&TypeText::new(Element::new(inner)).text());
                    }
                }
                _ => {}
            }
        }
        Self::normalize(&out)
    }

    /// The native type of the fragment, with its nullable flag; `None` when the text is empty.
    pub(crate) fn ty(&self) -> Option<Ty> {
        Ty::from_text(&self.text())
    }

    /// `? \Ns\A | null` becomes `?Ns\A|null`: whitespace (including NBSP) dropped, leading `\`
    /// removed from each member.
    fn normalize(raw: &str) -> String {
        let t: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
        let (q, rest) = match t.strip_prefix('?') {
            Some(r) => ("?", r.to_string()),
            None => ("", t.clone()),
        };
        let parts: Vec<String> = rest
            .split('|')
            .map(|p| p.trim_start_matches('\\').to_string())
            .collect();
        format!("{q}{}", parts.join("|"))
    }
}
