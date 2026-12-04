//! A docblock as the inputs give it: its description and its tags. The HTML pages show one summary
//! line, which is either the description or a single tag; the `structure.xml` lists the
//! description and each tag apart. `Doc` reads both alike: the docs, the deprecation, the
//! `@internal` flag, the template parameters and the types the tags name.

use super::types::Types;
use crate::base::convert::Scope;
use crate::model::{Deprecation, Symbol, TypeParam, TypeRef};
use std::iter::{empty, once};

/// A docblock: its description and its tags in order. A missing docblock is the empty one.
#[derive(Default)]
pub(crate) struct Doc {
    /// The description, the text before the tags.
    description: String,
    /// The tags, in order.
    tags: Vec<Tag>,
}

/// One tag of a docblock: its name without the `@`, and the text after the name.
pub(crate) struct Tag {
    /// The tag name, such as `param`.
    name: String,
    /// The text after the name, trimmed.
    body: String,
}

impl Doc {
    /// The docblock of a description and its tags, each a name and a body.
    pub(crate) fn new(description: String, tags: impl Iterator<Item = (String, String)>) -> Self {
        Self {
            description,
            tags: tags.map(|(name, body)| Tag { name, body }).collect(),
        }
    }

    /// The docblock a summary line gives: one tag when the line starts with `@`, and otherwise
    /// the description. A leading `*` and the space after it are not part of the line.
    pub(crate) fn summary(text: Option<&str>) -> Self {
        let text = text.unwrap_or("");
        let line = text.strip_prefix('*').unwrap_or(text);
        let line = line.strip_prefix(' ').unwrap_or(line).trim_end();
        match line.trim_start().strip_prefix('@') {
            Some(rest) => {
                let (name, body) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                Self::new(String::new(), once((name.into(), body.trim().into())))
            }
            None => Self::new(line.trim().into(), empty()),
        }
    }

    /// The tags with the given name, in order.
    fn tagged<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a Tag> {
        self.tags.iter().filter(move |tag| tag.name == name)
    }

    /// The symbol with the docs, the `@internal` flag and the deprecation of this docblock. The
    /// page's `flag` deprecates the symbol even without a `@deprecated` tag.
    pub(crate) fn apply(&self, flag: bool, symbol: Symbol) -> Symbol {
        Symbol {
            deprecated: self.deprecation(flag),
            internal: self.tagged("internal").next().is_some(),
            docs: Some(self.description.clone()).filter(|d| !d.is_empty()),
            ..symbol
        }
    }

    /// The deprecation of the `@deprecated` tag or the flag: a body that starts with a version
    /// gives the `since`, and the rest is the message.
    fn deprecation(&self, flag: bool) -> Option<Deprecation> {
        let tag = self.tagged("deprecated").next();
        let body = tag.map(|t| t.body.trim());
        let (since, message) = match body.map(|b| (b, b.split_once(' ').unwrap_or((b, "")))) {
            Some((_, (first, rest))) if first.starts_with(|c: char| c.is_ascii_digit()) => {
                (Some(first.to_string()), Some(rest.trim().to_string()))
            }
            Some((b, _)) => (None, Some(b.to_string())),
            None => (None, None),
        };
        (tag.is_some() || flag).then(|| Deprecation {
            message: message.filter(|m| !m.is_empty()),
            since,
            for_removal: false,
        })
    }

    /// The `@template` and `@template-covariant` parameters, each with the bound `of` names.
    pub(crate) fn type_params(&self, types: &Types, ns: &str) -> Vec<TypeParam> {
        let tags = self.tags.iter();
        let templates =
            tags.filter(|t| matches!(t.name.as_str(), "template" | "template-covariant"));
        let params = templates.filter_map(|tag| {
            let words: Vec<&str> = tag.body.split_whitespace().collect();
            let (name, rest) = words.split_first()?;
            let bound = rest.get(1).filter(|_| rest.first() == Some(&"of"));
            let bound = bound.map(|b| types.parse(b, Some(ns), None, &Scope::default()));
            Some(TypeParam {
                name: name.to_string(),
                bounds: bound.into_iter().collect(),
                variance: (tag.name != "template").then(|| "covariant".into()),
                default: None,
            })
        });
        params.collect()
    }

    /// The type of the first tag with the given name, when it names one.
    pub(crate) fn first(&self, name: &str) -> Option<&str> {
        let tag = self.tagged(name).next();
        tag.map(Tag::ty).filter(|ty| !ty.is_empty())
    }

    /// The first type the tags with the given name give.
    pub(crate) fn any(&self, name: &str) -> Option<&str> {
        self.tagged(name).map(Tag::ty).find(|ty| !ty.is_empty())
    }

    /// The type of each `@param` tag that names a parameter, by the parameter's name.
    pub(crate) fn params(&self) -> Vec<(&str, &str)> {
        let params = self.tagged("param").filter_map(|tag| {
            let (ty, rest) = tag.split();
            let name = rest.split_whitespace().next().unwrap_or("");
            let name = name.trim_start_matches(['&', '.']).trim_start_matches('$');
            (!name.is_empty() && !ty.starts_with('$')).then_some((name, ty))
        });
        params.collect()
    }

    /// The types the `@throws` tags name, each text once, in order.
    pub(crate) fn throws(&self, types: &Types, ns: &str, scope: &Scope) -> Vec<TypeRef> {
        let named = self
            .tagged("throws")
            .map(Tag::ty)
            .filter(|ty| !ty.is_empty());
        let thrown = named.map(|ty| types.parse(ty, Some(ns), Some(false), scope));
        thrown.fold(vec![], |kept: Vec<TypeRef>, ty| {
            let seen = kept.iter().any(|k| k.text == ty.text);
            kept.into_iter().chain((!seen).then_some(ty)).collect()
        })
    }
}

impl Tag {
    /// The leading type of the body and the rest after it. The type ends at the first whitespace
    /// outside brackets, so `array<int, string>` stays whole.
    pub(crate) fn split(&self) -> (&str, &str) {
        let body = self.body.as_str();
        let starts = Types::BRACKETS.top_starts(body);
        let blank = |&i: &usize| body[i..].starts_with(char::is_whitespace);
        let end = starts.into_iter().find(blank);
        let (ty, rest) = body.split_at(end.unwrap_or(body.len()));
        (ty, rest.trim())
    }

    /// The leading type of the body.
    fn ty(&self) -> &str {
        self.split().0
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "doc.test.rs"]
mod tests;
