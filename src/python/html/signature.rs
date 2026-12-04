//! The text of one rendered Python signature, read as a callable's parameters and return type or
//! as an attribute's annotation and value. Round, square and curly brackets and string literals are
//! read by the shared base scanner.

use super::arg_kind::ArgKind;
use super::parameter::Parameter;
use crate::base::html::Brackets;

/// The text of one rendered signature.
pub(super) struct Signature<'a>(pub(super) &'a str);

impl Signature<'_> {
    /// `name(params) -> returns` as a function heading is rendered.
    pub(super) fn callable(&self) -> (Vec<Parameter>, Option<String>) {
        let sig = self.0;
        let scan = Brackets::default();
        let Some(open) = sig.find('(') else {
            return (vec![], None);
        };
        let Some(close) = scan.matching_close(sig, open) else {
            return (vec![], None);
        };
        let returns = sig[close + 1..]
            .trim()
            .strip_prefix("->")
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());
        (Self::parameters(&sig[open + 1..close]), returns)
    }

    /// `name: annotation = value`, `name: annotation`, `name = value` or `name`.
    pub(super) fn attribute(&self) -> (Option<String>, Option<String>) {
        let scan = Brackets::default();
        let (head, value) = match scan.find_top(self.0, "=") {
            Some(i) => (
                self.0[..i].trim(),
                Some(self.0[i + 1..].trim().to_string()).filter(|v| !v.is_empty()),
            ),
            None => (self.0.trim(), None),
        };
        let ann = scan
            .find_top(head, ":")
            .map(|i| head[i + 1..].trim().to_string())
            .filter(|a| !a.is_empty());
        (ann, value)
    }

    /// Parameters of a rendered parameter list. A `/` marks the parameters before it as
    /// positional-only, a bare `*` or `*name` makes the rest keyword-only.
    fn parameters(inside: &str) -> Vec<Parameter> {
        let mut out: Vec<Parameter> = vec![];
        let mut keyword_only = false;
        for piece in Brackets::default().split_top(inside, ',') {
            let p = piece.trim();
            if p.is_empty() {
                continue;
            }
            if p == "/" {
                for q in out
                    .iter_mut()
                    .filter(|q| q.kind == ArgKind::PositionalOrKeyword)
                {
                    q.kind = ArgKind::PositionalOnly;
                }
            } else if p == "*" {
                keyword_only = true;
            } else if let Some(rest) = p.strip_prefix("**") {
                out.push(Parameter::from_text(rest, ArgKind::VariadicKeyword));
            } else if let Some(rest) = p.strip_prefix('*') {
                out.push(Parameter::from_text(rest, ArgKind::VariadicPositional));
                keyword_only = true;
            } else {
                let kind = if keyword_only {
                    ArgKind::KeywordOnly
                } else {
                    ArgKind::PositionalOrKeyword
                };
                out.push(Parameter::from_text(p, kind));
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "signature.test.rs"]
mod tests;
