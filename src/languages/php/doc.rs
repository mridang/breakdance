//! Docblocks: the description and the tags of one raw docblock, the type a tag gives, the
//! deprecation and the template parameters a docblock declares, and the tags of a callable that
//! its signature does not show (the `@param`, `@return` and `@throws` types).

use crate::languages::php::types::{Ctx, Scope};
use crate::model::*;
use std::collections::BTreeMap;
use std::ops::ControlFlow;

/// A parsed docblock: the description and its tags in order.
pub(crate) struct Doc {
    /// The description, the text before the first tag.
    pub(crate) description: String,
    /// The tags, in order.
    pub(crate) tags: Vec<DocTag>,
}

/// The state of a docblock parse: the description lines and the tags so far.
#[derive(Default)]
struct Parsed {
    /// The description lines, before the first tag.
    desc: Vec<String>,
    /// The tags, in order.
    tags: Vec<DocTag>,
}

impl Doc {
    /// Parses a raw docblock into its description and tags, joining continuation lines into the
    /// tag they continue.
    pub(crate) fn parse(raw: &str) -> Doc {
        let parsed = raw
            .lines()
            .map(clean_line)
            .fold(Parsed::default(), |parsed, l| {
                let t = l.trim_start();
                if let Some(rest) = t.strip_prefix('@') {
                    let (name, body) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                    let tag = DocTag {
                        name: name.to_string(),
                        body: body.trim().to_string(),
                    };
                    Parsed {
                        tags: parsed.tags.into_iter().chain([tag]).collect(),
                        ..parsed
                    }
                } else if !parsed.tags.is_empty() {
                    if t.is_empty() {
                        parsed
                    } else {
                        Parsed {
                            tags: append_to_last(parsed.tags, t),
                            ..parsed
                        }
                    }
                } else {
                    Parsed {
                        desc: parsed.desc.into_iter().chain([l]).collect(),
                        ..parsed
                    }
                }
            });
        Doc {
            description: parsed.desc.join("\n").trim().to_string(),
            tags: parsed.tags,
        }
    }

    /// The first tag with the given name, such as `deprecated`.
    pub(crate) fn tag(&self, name: &str) -> Option<&DocTag> {
        self.tags.iter().find(|t| t.name == name)
    }

    /// Whether the docblock has a tag with the given name.
    pub(crate) fn has_tag(&self, name: &str) -> bool {
        self.tag(name).is_some()
    }
}

/// One docblock line without its comment markers and indentation.
fn clean_line(line: &str) -> String {
    let l = line.trim();
    let l = l.strip_prefix("/**").unwrap_or(l);
    let l = l.strip_suffix("*/").unwrap_or(l);
    let l = l.trim();
    let l = l.strip_prefix('*').unwrap_or(l);
    l.strip_prefix(' ').unwrap_or(l).trim_end().to_string()
}

/// Adds `extra` to the body of the last tag, after a space.
fn append_to_last(tags: Vec<DocTag>, extra: &str) -> Vec<DocTag> {
    let last = tags.len().saturating_sub(1);
    tags.into_iter()
        .enumerate()
        .map(|(i, tag)| {
            if i == last {
                DocTag {
                    body: format!("{} {extra}", tag.body),
                    ..tag
                }
            } else {
                tag
            }
        })
        .collect()
}

/// One tag of a docblock: its name and the text after the name.
pub(crate) struct DocTag {
    /// The tag name, without its `@`.
    pub(crate) name: String,
    /// The text after the name.
    pub(crate) body: String,
}

impl DocTag {
    /// Takes the leading type token of a tag body (balanced brackets) and the remainder after it.
    pub(crate) fn split_type(body: &str) -> (String, String) {
        let end = split_at_depth_zero(body, char::is_whitespace);
        (body[..end].to_string(), body[end..].trim().to_string())
    }

    /// The type this tag gives, as a [`TypeRef`] marked against the type parameters in `scope`.
    /// `None` when the body has no type, or starts with a `$variable` instead of one.
    pub(crate) fn doc_type(&self, ctx: &Ctx, ns: &str, scope: &Scope) -> Option<TypeRef> {
        let (ty, _) = Self::split_type(&self.body);
        if ty.is_empty() || ty.starts_with('$') {
            return None;
        }
        Some(scope.mark(ctx.type_ref(&ty, false, ns, None)))
    }
}

/// The byte index of the first character that `stop` accepts outside any bracket. Brackets `<>`,
/// `()`, `{}` and `[]` raise the depth, so a space inside `array<int, string>` does not stop the
/// scan. The length of the text when nothing stops it.
fn split_at_depth_zero(text: &str, stop: fn(char) -> bool) -> usize {
    text.char_indices()
        .try_fold(0i32, |depth, (i, ch)| match ch {
            '<' | '(' | '{' | '[' => ControlFlow::Continue(depth + 1),
            '>' | ')' | '}' | ']' => ControlFlow::Continue(depth - 1),
            c if stop(c) && depth == 0 => ControlFlow::Break(i),
            _ => ControlFlow::Continue(depth),
        })
        .break_value()
        .unwrap_or(text.len())
}

impl Deprecation {
    /// The deprecation of a symbol, read from its docblock `@deprecated` tag or the page's flag. A
    /// tag body that starts with a version number gives the `since`; the rest is the message.
    pub(crate) fn read(doc: Option<&Doc>, flag: bool) -> Option<Deprecation> {
        let tag = doc.and_then(|d| d.tag("deprecated"));
        if tag.is_none() && !flag {
            return None;
        }
        let (since, message) = match tag {
            None => (None, None),
            Some(t) => {
                let b = t.body.trim();
                let (first, rest) = b.split_once(' ').unwrap_or((b, ""));
                if first.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    (
                        Some(first.to_string()),
                        (!rest.is_empty()).then(|| rest.trim().to_string()),
                    )
                } else {
                    (None, (!b.is_empty()).then(|| b.to_string()))
                }
            }
        };
        Some(Deprecation {
            message,
            since,
            for_removal: false,
        })
    }
}

impl TypeParam {
    /// The `@template` and `@template-covariant` tags of a docblock, in order, as type parameters.
    /// A
    /// tag `@template T of Bound` gives the bound; a covariant tag gives the variance.
    pub(crate) fn from_doc(ctx: &Ctx, doc: Option<&Doc>, ns: &str) -> Vec<TypeParam> {
        let Some(doc) = doc else {
            return vec![];
        };
        doc.tags
            .iter()
            .filter(|t| t.name == "template" || t.name == "template-covariant")
            .filter_map(|t| {
                let words: Vec<&str> = t.body.split_whitespace().collect();
                let (name, rest) = words.split_first()?;
                let bounds = match rest {
                    ["of", bound, ..] => vec![ctx.type_ref(bound, false, ns, None)],
                    _ => vec![],
                };
                Some(TypeParam {
                    name: name.to_string(),
                    bounds,
                    variance: (t.name != "template").then(|| "covariant".into()),
                    default: None,
                })
            })
            .collect()
    }
}

/// What a callable's docblock says beyond its native signature.
#[derive(Default)]
pub(crate) struct MethodDocs {
    /// The docblock type of each parameter, keyed by parameter name.
    pub(crate) param_types: BTreeMap<String, TypeRef>,
    /// The docblock return type, the last `@return` that has a type.
    pub(crate) return_type: Option<TypeRef>,
    /// The thrown types, without duplicates.
    pub(crate) throws: Vec<TypeRef>,
}

impl MethodDocs {
    /// Reads the tags of a callable's docblock. The docblock types are marked against `scope`.
    pub(crate) fn read(ctx: &Ctx, doc: Option<&Doc>, ns: &str, scope: &Scope) -> Self {
        let Some(doc) = doc else {
            return MethodDocs::default();
        };
        doc.tags
            .iter()
            .fold(MethodDocs::default(), |docs, t| match t.name.as_str() {
                "param" => docs.add_param(ctx, t, ns, scope),
                "return" => match t.doc_type(ctx, ns, scope) {
                    Some(ty) => MethodDocs {
                        return_type: Some(ty),
                        ..docs
                    },
                    None => docs,
                },
                "throws" => docs.add_throws(ctx, t, ns),
                _ => docs,
            })
    }

    /// Records the type of a `@param` tag under its parameter name. A `$variable` type, or a tag
    /// with no name, gives nothing.
    fn add_param(self, ctx: &Ctx, tag: &DocTag, ns: &str, scope: &Scope) -> Self {
        let (ty, rest) = DocTag::split_type(&tag.body);
        let name = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_start_matches(['&', '.'])
            .trim_start_matches('$');
        if name.is_empty() || ty.starts_with('$') {
            return self;
        }
        let t = scope.mark(ctx.type_ref(&ty, false, ns, None));
        MethodDocs {
            param_types: self
                .param_types
                .into_iter()
                .chain([(name.to_string(), t)])
                .collect(),
            ..self
        }
    }

    /// Records the type of a `@throws` tag unless the same type is already listed.
    fn add_throws(self, ctx: &Ctx, tag: &DocTag, ns: &str) -> Self {
        let (ty, _) = DocTag::split_type(&tag.body);
        if ty.is_empty() {
            return self;
        }
        let t = ctx.type_ref(&ty, false, ns, Some(false));
        if self.throws.iter().any(|x| x.text == t.text) {
            return self;
        }
        MethodDocs {
            throws: self.throws.into_iter().chain([t]).collect(),
            ..self
        }
    }
}
