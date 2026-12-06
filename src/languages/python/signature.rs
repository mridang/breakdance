//! The text of one rendered Python signature: a callable's parameters and return type, or an
//! attribute's annotation and value. Round, square and curly brackets and string literals are read
//! by the shared base scanner.

use super::model::{ArgKind, Parameter};
use crate::base::html::Brackets;

/// A rendered callable heading, `name(params) -> returns`.
pub(super) struct Callable<'a>(pub(super) &'a str);

impl Callable<'_> {
    /// The parameters and return type. A heading with no parameter list has neither.
    pub(super) fn split(self) -> (Vec<Parameter>, Option<String>) {
        let sig = self.0;
        let scan = Brackets::default();
        let open_close = sig
            .find('(')
            .and_then(|open| scan.matching_close(sig, open).map(|close| (open, close)));
        match open_close {
            Some((open, close)) => (
                ParamList(&sig[open + 1..close]).parse(),
                Returns(&sig[close + 1..]).text(),
            ),
            None => (vec![], None),
        }
    }
}

/// The text after a parameter list, where a return type is given as `-> type`.
struct Returns<'a>(&'a str);

impl Returns<'_> {
    /// The return type, or none when the text gives none. A definition's text runs on past the
    /// type into the colon that opens its body, which ends the type.
    fn text(self) -> Option<String> {
        let rest = self.0.trim().strip_prefix("->")?;
        let end = Brackets::default()
            .find_top(rest, ":")
            .unwrap_or(rest.len());
        let text = rest[..end].trim();
        (!text.is_empty()).then(|| text.to_string())
    }
}

/// A rendered attribute, `name: annotation = value`, `name: annotation`, `name = value` or `name`.
pub(super) struct Attribute<'a>(pub(super) &'a str);

impl Attribute<'_> {
    /// The annotation and the value, each when the text gives one.
    pub(super) fn split(self) -> (Option<String>, Option<String>) {
        let scan = Brackets::default();
        let (head, value) = match scan.find_top(self.0, "=") {
            Some(i) => (
                self.0[..i].trim(),
                Some(self.0[i + 1..].trim().to_string()).filter(|v| !v.is_empty()),
            ),
            None => (self.0.trim(), None),
        };
        let annotation = scan
            .find_top(head, ":")
            .map(|i| head[i + 1..].trim().to_string())
            .filter(|a| !a.is_empty());
        (annotation, value)
    }
}

/// A rendered parameter list. The list is split with the default brackets, not the parameter
/// rules: in Python a `<` or `>` in a default is a comparison, so angle brackets must not open or
/// close a group here.
struct ParamList<'a>(&'a str);

impl ParamList<'_> {
    /// The parameters in order. A `/` marks the parameters before it as positional-only, and a
    /// bare `*` or `*name` makes the rest keyword-only.
    fn parse(self) -> Vec<Parameter> {
        Brackets::default()
            .split_top(self.0, ',')
            .into_iter()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .fold(
                (Params::default(), false),
                |(params, keyword_only), p| match p {
                    "/" => (params.positional_only(), keyword_only),
                    "*" => (params, true),
                    _ => match (p.strip_prefix("**"), p.strip_prefix('*')) {
                        (Some(rest), _) => (
                            params.with(ParamText(rest).read(ArgKind::VariadicKeyword)),
                            keyword_only,
                        ),
                        (None, Some(rest)) => (
                            params.with(ParamText(rest).read(ArgKind::VariadicPositional)),
                            true,
                        ),
                        (None, None) => {
                            let kind = if keyword_only {
                                ArgKind::KeywordOnly
                            } else {
                                ArgKind::PositionalOrKeyword
                            };
                            (params.with(ParamText(p).read(kind)), keyword_only)
                        }
                    },
                },
            )
            .0
            .0
    }
}

/// The parameters read so far, in order.
#[derive(Default)]
struct Params(Vec<Parameter>);

impl Params {
    /// These parameters with one more added at the end.
    fn with(self, param: Parameter) -> Self {
        Self(self.0.into_iter().chain(std::iter::once(param)).collect())
    }

    /// These parameters with each positional-or-keyword one made positional-only.
    fn positional_only(self) -> Self {
        Self(
            self.0
                .into_iter()
                .map(|q| {
                    if q.kind == ArgKind::PositionalOrKeyword {
                        Parameter {
                            kind: ArgKind::PositionalOnly,
                            ..q
                        }
                    } else {
                        q
                    }
                })
                .collect(),
        )
    }
}

/// One parameter's text, `name: annotation = default`, with the missing parts left out.
struct ParamText<'a>(&'a str);

impl ParamText<'_> {
    /// The parameter of the given kind.
    fn read(self, kind: ArgKind) -> Parameter {
        let scan = Brackets::default();
        let (head, default) = match scan.find_top(self.0, "=") {
            Some(i) => (&self.0[..i], Some(self.0[i + 1..].trim().to_string())),
            None => (self.0, None),
        };
        let (name, annotation) = match scan.find_top(head, ":") {
            Some(i) => (&head[..i], Some(head[i + 1..].trim().to_string())),
            None => (head, None),
        };
        Parameter {
            name: name.trim().to_string(),
            kind,
            annotation: annotation.filter(|a| !a.is_empty()),
            default: default.filter(|d| !d.is_empty()),
        }
    }
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
