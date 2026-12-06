//! The documentation of a YARD object: the docstring read as plain text, and the tags its tag
//! sections and notes give, with what the snapshot takes from them.

use super::rbs::{RbsParam, RbsSignature};
use crate::base::html::spec::Member;
use crate::base::html::{Child, Node, collapse_whitespace};
use crate::model::Deprecation;
use serde_json::{Value, json};

/// The tags that have a model slot of their own, and so are not annotations.
const MAPPED: &str = "param return raise deprecated example option yieldparam yieldreturn";

/// Reads a `div.docstring` as plain text: notes are left out, each paragraph, list, item and
/// table is a paragraph of its own, a line break is a space, and a code block keeps its lines.
pub(crate) struct Docstring;

/// One piece of a docstring as it is read: a run of text, or the end of a block, which carries
/// the code it holds when it is a code block.
enum Piece {
    /// A run of text, as written.
    Text(String),
    /// The end of a block, with its code when it is a code block.
    End(Option<String>),
}

impl Docstring {
    /// The docstring's paragraphs separated by blank lines, or none when it has no text.
    pub(crate) fn text(node: Node<'_>) -> Option<String> {
        let paragraphs = Self::paragraphs(&Self::pieces(node));
        (!paragraphs.is_empty()).then(|| paragraphs.join("\n\n"))
    }

    /// The pieces of an element's children, in document order.
    fn pieces(node: Node<'_>) -> Vec<Piece> {
        node.nodes()
            .into_iter()
            .flat_map(|child| match child {
                Child::Text(text) => vec![Piece::Text(text.to_string())],
                Child::Element(el) if el.has_class("note") => vec![],
                Child::Element(el) => match el.tag() {
                    "pre" => vec![Piece::End(Self::code(el))],
                    "p" | "div" | "ul" | "ol" | "li" | "table" => [Piece::End(None)]
                        .into_iter()
                        .chain(Self::pieces(el))
                        .chain([Piece::End(None)])
                        .collect(),
                    "br" => vec![Piece::Text(" ".into())],
                    _ => Self::pieces(el),
                },
            })
            .collect()
    }

    /// The lines of a code block without the blank lines around it, or none when it is empty.
    fn code(pre: Node<'_>) -> Option<String> {
        let code = pre.raw_text();
        let code = code.trim_matches('\n').trim_end();
        (!code.is_empty()).then(|| code.to_string())
    }

    /// Each run of text between block ends collapsed to one line, then each code block as it is.
    fn paragraphs(pieces: &[Piece]) -> Vec<String> {
        pieces
            .split_inclusive(|piece| matches!(piece, Piece::End(_)))
            .flat_map(|run| {
                let (code, text) = match run.split_last() {
                    Some((Piece::End(code), before)) => (code.clone(), before),
                    _ => (None, run),
                };
                let line: String = text
                    .iter()
                    .map(|piece| match piece {
                        Piece::Text(text) => text.as_str(),
                        Piece::End(_) => "",
                    })
                    .collect();
                let line = collapse_whitespace(&line);
                (!line.is_empty()).then_some(line).into_iter().chain(code)
            })
            .collect()
    }
}

/// One YARD tag, a member of a tag section or a note: its kind is the tag's name.
#[derive(Clone, Copy)]
pub(crate) struct Tag<'a>(&'a Member);

impl<'a> Tag<'a> {
    /// The tag's name, such as `param`, `return`, `see` or `deprecated`.
    pub(crate) fn kind(&self) -> &'static str {
        self.0.kind
    }

    /// The parameter or item the tag names.
    pub(crate) fn name(&self) -> Option<&'a str> {
        self.0.values.text("name")
    }

    /// The YARD types the tag lists.
    pub(crate) fn types(&self) -> &'a [String] {
        self.0.values.list("types")
    }

    /// The tag's text: `private` for the private API note, an example's code trimmed, and
    /// otherwise its description when it has one.
    pub(crate) fn text(&self) -> Option<&'a str> {
        let text = self.0.values.text("text");
        match self.kind() {
            "api" => Some("private"),
            "example" => text.map(str::trim),
            _ => text.filter(|t| !t.is_empty()),
        }
    }

    /// The tag as an object holding each field it has.
    fn json(&self) -> Value {
        let types = self.types();
        let fields = [
            ("tag", Some(Value::from(self.kind()))),
            ("name", self.name().map(Value::from)),
            ("types", (!types.is_empty()).then(|| json!(types))),
            ("text", self.text().map(Value::from)),
        ];
        Value::Object(
            fields
                .into_iter()
                .filter_map(|(key, value)| Some((key.to_string(), value?)))
                .collect(),
        )
    }
}

/// The documentation of one object: its docstring, its tags followed by its notes, and the RBS
/// signature its page shows, which gives the types the tags do not.
pub(crate) struct Doc<'a> {
    /// The docstring as plain text.
    text: Option<&'a str>,
    /// The tags, in the order the page gives them, then the docstring's notes.
    tags: Vec<Tag<'a>>,
    /// The RBS signature the member carries, when its page shows one that parses.
    signature: Option<RbsSignature>,
}

impl<'a> Doc<'a> {
    /// The documentation of a member that nests a docstring and a tag list.
    pub(crate) fn of(member: &'a Member) -> Self {
        let docstring = member.children_of("docstring").into_iter().next();
        let tags = member.children_of("tags").into_iter().next();
        let signature = member
            .children_of("signature")
            .into_iter()
            .next()
            .and_then(|sig| sig.values.text("text"))
            .and_then(RbsSignature::parse);
        Self {
            text: docstring.and_then(|d| d.values.text("text")),
            tags: tags
                .into_iter()
                .chain(docstring)
                .flat_map(|section| &section.children)
                .map(Tag)
                .collect(),
            signature,
        }
    }

    /// The documentation of a docstring with no tags.
    pub(crate) fn plain(text: Option<&'a str>) -> Self {
        Self {
            text,
            tags: vec![],
            signature: None,
        }
    }

    /// The docstring without its `:nodoc:` marks, or none when nothing is left.
    pub(crate) fn clean(&self) -> Option<String> {
        let text = self.text.unwrap_or("").replace(":nodoc:", "");
        let text = text.trim();
        (!text.is_empty()).then(|| text.to_string())
    }

    /// True when the docstring carries `:nodoc:` or a note marks the object as private API.
    pub(crate) fn internal(&self) -> bool {
        self.text.unwrap_or("").contains(":nodoc:")
            || self
                .tags
                .iter()
                .any(|t| t.kind() == "api" && t.text().map(str::trim) == Some("private"))
    }

    /// The deprecation a `@deprecated` tag records, or a bare one when `flagged` says so.
    pub(crate) fn deprecation(&self, flagged: bool) -> Option<Deprecation> {
        let tag = self.tags.iter().find(|t| t.kind() == "deprecated");
        (flagged || tag.is_some()).then(|| Deprecation {
            message: tag
                .and_then(Tag::text)
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map(String::from),
            since: None,
            for_removal: false,
        })
    }

    /// The tags with no model slot as `@tag text` annotations. A tag equal to the one before it is
    /// kept once.
    pub(crate) fn annotations(&self) -> Vec<String> {
        let all: Vec<String> = self
            .tags
            .iter()
            .filter(|t| !MAPPED.split_whitespace().any(|m| m == t.kind()))
            .map(|t| collapse_whitespace(&format!("@{} {}", t.kind(), t.text().unwrap_or(""))))
            .collect();
        all.chunk_by(|a, b| a == b)
            .map(|run| run[0].clone())
            .collect()
    }

    /// The types of the first tag of `kind`, for the parameter `name` when one is given, else the
    /// RBS signature's return type for `return`. None when neither lists any.
    pub(crate) fn types(&self, kind: &str, name: Option<&str>) -> Option<Vec<String>> {
        let tagged = self
            .tags
            .iter()
            .find(|t| {
                t.kind() == kind
                    && name.is_none_or(|n| {
                        t.name().map(|x| x.trim_start_matches(['*', '&'])) == Some(n)
                    })
            })
            .map(|t| t.types().to_vec())
            .filter(|types| !types.is_empty());
        tagged.or_else(|| match kind {
            "return" => self
                .signature
                .as_ref()?
                .returns
                .clone()
                .map(|ret| vec![ret]),
            _ => None,
        })
    }

    /// The parameters the page gives in position order: the RBS signature's when the page shows
    /// one, else the `@param` tags, whose unnamed ones (RBS types YARD shows without a name) keep
    /// no name.
    pub(crate) fn rbs_params(&self) -> Vec<RbsParam> {
        if let Some(sig) = &self.signature {
            return sig.params.clone();
        }
        self.tags
            .iter()
            .filter(|t| t.kind() == "param")
            .filter(|t| !t.types().is_empty())
            .map(|t| RbsParam {
                name: t
                    .name()
                    .map(|n| n.trim_start_matches(['*', '&']))
                    .filter(|n| !n.is_empty())
                    .map(String::from),
                ty: t.types().join(" | "),
            })
            .collect()
    }

    /// The types of the parameter at position `at` named `name`: its `@param` tag, else the page's
    /// parameter with that name, else the one at that position when it has no name.
    pub(crate) fn param_types(&self, at: usize, name: &str) -> Option<Vec<String>> {
        self.types("param", Some(name)).or_else(|| {
            let params = self.rbs_params();
            let param = params
                .iter()
                .find(|p| p.name.as_deref() == Some(name))
                .or_else(|| params.get(at).filter(|p| p.name.is_none()))?;
            Some(vec![param.ty.clone()])
        })
    }

    /// Every type the `@raise` tags list, in order.
    pub(crate) fn raises(&self) -> Vec<&'a String> {
        self.tags
            .iter()
            .filter(|t| t.kind() == "raise")
            .flat_map(Tag::types)
            .collect()
    }

    /// The tags as the `tags` entry of a symbol's ext, unless there are none.
    pub(crate) fn tags_json(&self) -> Option<Value> {
        (!self.tags.is_empty()).then(|| Value::Array(self.tags.iter().map(Tag::json).collect()))
    }

    /// The `@example` tags as the `examples` entry of a symbol's ext, unless there are none.
    pub(crate) fn examples(&self) -> Option<Value> {
        let examples: Vec<Value> = self
            .tags
            .iter()
            .filter(|t| t.kind() == "example")
            .map(|t| json!({"name": t.name(), "text": t.text()}))
            .collect();
        (!examples.is_empty()).then_some(Value::Array(examples))
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "doc.test.rs"]
mod tests;
