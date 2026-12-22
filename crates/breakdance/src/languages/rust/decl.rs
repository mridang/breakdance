//! Rust declaration text as rustdoc renders it: generic parameters, where-clauses, function
//! headings, impl headers, constants, re-exports and deprecation badges, each read at the top
//! level of Rust's brackets.

use crate::base::html::Brackets;
use crate::model::Deprecation;
use std::iter::once;

/// Declaration text, scanned at the top level of Rust's brackets.
#[derive(Clone, Copy)]
pub(crate) struct Text<'a>(pub(crate) &'a str);

impl<'a> Text<'a> {
    /// Round, square and angle brackets. A `>` that ends `->` or `=>` closes nothing, and a `'`
    /// opens a lifetime rather than a literal, so there are no quotes.
    const BRACKETS: Brackets = Brackets {
        pairs: &[('(', ')'), ('[', ']'), ('<', '>')],
        quotes: &[],
        arrows: &["->", "=>"],
    };

    /// The index of the bracket that closes the one at `open`.
    pub(crate) fn matching(self, open: usize) -> Option<usize> {
        Self::BRACKETS.matching_close(self.0, open)
    }

    /// The trimmed, non-empty parts between each top-level `sep`.
    pub(crate) fn split(self, sep: char) -> Vec<String> {
        Self::BRACKETS.split_trimmed(self.0, sep, false)
    }

    /// The text before and after the first top-level `pat`, both trimmed.
    pub(crate) fn around(self, pat: &str) -> Option<(&'a str, &'a str)> {
        let at = Self::BRACKETS.find_top(self.0, pat)?;
        Some((self.0[..at].trim(), self.0[at + pat.len()..].trim()))
    }

    /// `pat: Type` split at the first top-level single colon, both sides trimmed. The colons of a
    /// `::` path separator do not count.
    pub(crate) fn colon(self) -> Option<(&'a str, &'a str)> {
        let b = self.0.as_bytes();
        let at = Self::BRACKETS.top_starts(self.0).into_iter().find(|&i| {
            b[i] == b':' && b.get(i + 1) != Some(&b':') && (i == 0 || b[i - 1] != b':')
        })?;
        Some((self.0[..at].trim(), self.0[at + 1..].trim()))
    }

    /// The leading identifier, or with `path` the leading path such as `a::b::C`.
    pub(crate) fn ident(self, path: bool) -> &'a str {
        let word = |c: char| c.is_alphanumeric() || c == '_' || (path && c == ':');
        &self.0[..self.0.find(|c| !word(c)).unwrap_or(self.0.len())]
    }

    /// The text without the `&`, `*`, lifetime, `mut`, `dyn`, `impl`, `const` and `unsafe`
    /// in front of its head type.
    pub(crate) fn unqualified(self) -> &'a str {
        let t = self.0.trim_start();
        let t = match t.strip_prefix(['&', '*']) {
            Some(rest) => rest,
            None if t.starts_with('\'') => t.split_once(' ').map_or("", |x| x.1),
            None => t,
        };
        let words = ["mut ", "dyn ", "impl ", "const ", "unsafe "];
        let t = words.iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
        if t == self.0 {
            t
        } else {
            Text(t).unqualified()
        }
    }

    /// The type arguments of a type, lifetimes left out: those of `Name<...>`, the elements of a
    /// tuple, or the element type of an array.
    pub(crate) fn args(self) -> Vec<String> {
        let s = self.unqualified();
        let open = match s.starts_with(['(', '[']) {
            true => Some(0),
            false => Some(Text(s).ident(true).len()).filter(|&n| s[n..].starts_with('<')),
        };
        let Some((open, close)) = open.and_then(|at| Some((at, Text(s).matching(at)?))) else {
            return vec![];
        };
        let inner = Text(&s[open + 1..close]);
        let parts = match s.starts_with('[') {
            true => inner.split(';').into_iter().take(1).collect(),
            false => inner.split(','),
        };
        parts.into_iter().filter(|p| !p.starts_with('\'')).collect()
    }

    /// The generic parameters of a leading `<...>`, and the text after them.
    pub(crate) fn generics(self) -> (Vec<Generic>, &'a str) {
        let s = self.0.trim_start();
        match s.starts_with('<').then(|| Text(s).matching(0)).flatten() {
            Some(close) => (Generic::list(&s[1..close]), &s[close + 1..]),
            None => (vec![], s),
        }
    }

    /// The predicates of a where-clause, each as its left side and its `+`-separated bounds.
    pub(crate) fn predicates(self) -> Vec<(String, Vec<String>)> {
        let t = self.0.trim();
        let body = Text(t.strip_prefix("where").unwrap_or(t));
        body.split(',')
            .iter()
            .filter_map(|p| {
                let (lhs, rhs) = Text(p).colon()?;
                Some((lhs.to_string(), Text(rhs).split('+')))
            })
            .collect()
    }

    /// The receiver a parameter spells, if it is one: `value`, `ref`, `ref_mut` or `typed`.
    pub(crate) fn receiver(self) -> Option<&'static str> {
        let words = self
            .0
            .split_whitespace()
            .flat_map(|w| match w.strip_prefix('&') {
                Some(rest) if !rest.is_empty() && !rest.starts_with('\'') => vec!["&", rest],
                Some(_) => vec!["&"],
                None => vec![w],
            });
        match words.collect::<Vec<_>>().as_slice() {
            ["self"] | ["mut", "self"] => Some("value"),
            ["&", "self"] => Some("ref"),
            ["&", "mut", "self"] => Some("ref_mut"),
            [w, ..] | ["mut", w, ..] if w.starts_with("self:") => Some("typed"),
            _ => None,
        }
    }

    /// The type and the value after a constant's name: `: u8 = 3;` gives `u8` and `3`.
    pub(crate) fn typed(self) -> (&'a str, Option<&'a str>) {
        let body = self.0.trim().trim_start_matches(':');
        let body = body.trim_end_matches(';').trim();
        match Text(body).around(" = ") {
            Some((ty, value)) => (ty, Some(value)),
            None => (body, None),
        }
    }

    /// An impl header's generic parameters and the rest: `impl<T> Clone for Pt<T>` gives `T`
    /// and `Clone for Pt<T>`.
    pub(crate) fn impl_header(self) -> (&'a str, &'a str) {
        let t = self.0.trim();
        let s = t.strip_prefix("impl").unwrap_or(t).trim_start();
        match s.starts_with('<').then(|| Text(s).matching(0)).flatten() {
            Some(close) => (&s[1..close], s[close + 1..].trim()),
            None => ("", s),
        }
    }

    /// The name a `pub use path::Item as Alias;` re-export exports; none for a glob.
    pub(crate) fn export(self) -> Option<&'a str> {
        let spec = self.0.trim_start_matches("pub ").trim_start_matches("use ");
        let spec = spec.trim_end_matches(';').trim();
        (!spec.ends_with('*')).then(|| match spec.split_once(" as ") {
            Some((_, alias)) => alias.trim(),
            None => spec.rsplit("::").next().unwrap_or(spec),
        })
    }

    /// Whether a `pub use path::*;` re-export is a glob.
    pub(crate) fn is_glob(self) -> bool {
        self.0.trim_end_matches(';').trim().ends_with('*')
    }

    /// The deprecation a stability badge records: `Deprecated since 1.2.0: use x`, or
    /// `Deprecated: x`.
    pub(crate) fn deprecation(self) -> Deprecation {
        let text = |s: &str| Some(s.trim().to_string()).filter(|t| !t.is_empty());
        let rest = self.0.trim_start_matches("Deprecated").trim_start();
        let (since, message) = match rest.strip_prefix("since ") {
            Some(r) => {
                let (since, message) = r.split_once(':').unwrap_or((r, ""));
                (Some(since.trim().to_string()), text(message))
            }
            None => (None, text(rest.strip_prefix(':').unwrap_or(""))),
        };
        Deprecation {
            message,
            since,
            for_removal: false,
        }
    }
}

/// One declared generic parameter: its name, its bounds and default, or a const parameter's type.
#[derive(Default)]
pub(crate) struct Generic {
    /// The parameter's name; a lifetime keeps its `'`.
    pub(crate) name: String,
    /// The bounds after the colon.
    pub(crate) bounds: Vec<String>,
    /// The default after `=`.
    pub(crate) default: Option<String>,
    /// The type of a const parameter.
    pub(crate) konst: Option<String>,
}

impl Generic {
    /// The parameters written between `<` and `>`, in order.
    pub(crate) fn list(inner: &str) -> Vec<Self> {
        Text(inner).split(',').iter().map(|p| Self::of(p)).collect()
    }

    /// One parameter: `const N: usize`, a lifetime whose bounds are dropped, or `T: Bound = D`.
    fn of(p: &str) -> Self {
        if let Some(rest) = p.strip_prefix("const ") {
            let (head, default) = Text(rest)
                .around(" = ")
                .map_or((rest, None), |(h, d)| (h, Some(d.to_string())));
            let (name, ty) = Text(head).colon().unwrap_or((head.trim(), ""));
            return Self::named(name, vec![], default, Some(ty.to_string()));
        }
        if p.starts_with('\'') {
            let name = p.split(|c: char| c == ':' || c.is_whitespace()).next();
            return Self::named(name.unwrap_or(""), vec![], None, None);
        }
        let (head, default) = Text(p)
            .around(" = ")
            .map_or((p, None), |(h, d)| (h, Some(d)));
        let (name, bounds) = match Text(head).colon() {
            Some((name, bounds)) => (name, Text(bounds).split('+')),
            None => (head.trim(), vec![]),
        };
        Self::named(name, bounds, default.map(String::from), None)
    }

    /// A parameter with the given parts.
    fn named(
        name: &str,
        bounds: Vec<String>,
        default: Option<String>,
        konst: Option<String>,
    ) -> Self {
        Self {
            name: name.to_string(),
            bounds,
            default,
            konst,
        }
    }
}

/// A function declaration or a method heading, read from its whitespace-collapsed text.
pub(crate) struct Callable<'a> {
    /// The modifiers before `fn`: `const`, `async`, `unsafe`, `default` and `extern "abi"`.
    pub(crate) modifiers: Vec<String>,
    /// The function's name.
    pub(crate) name: &'a str,
    /// The generic parameters.
    pub(crate) generics: Vec<Generic>,
    /// The parameters as written.
    pub(crate) params: Vec<String>,
    /// The return type as written.
    pub(crate) ret: Option<&'a str>,
}

impl<'a> Callable<'a> {
    /// Reads `pub unsafe extern "C" fn name<T>(a: T) -> u8`; none when the text is not one.
    pub(crate) fn parse(text: &'a str) -> Option<Self> {
        let (head, rest) = match text.strip_prefix("fn ") {
            Some(rest) => ("", rest),
            None => text.split_once(" fn ")?,
        };
        let name = Text(rest).ident(false);
        let (generics, after) = Text(&rest[name.len()..]).generics();
        let after = after.trim_start();
        let close = after
            .starts_with('(')
            .then(|| Text(after).matching(0))
            .flatten()?;
        let ret = after[close + 1..]
            .trim_start()
            .strip_prefix("->")
            .map(str::trim);
        Some(Self {
            modifiers: Self::modifiers(&head.split_whitespace().collect::<Vec<_>>()),
            name,
            generics,
            params: Text(&after[1..close]).split(','),
            ret: ret.filter(|r| !r.is_empty()),
        })
    }

    /// The modifier words, in order. `extern` takes the word after it as its ABI, `"C"` when
    /// there is none.
    fn modifiers(words: &[&str]) -> Vec<String> {
        match words {
            [] => vec![],
            [w @ ("const" | "async" | "unsafe" | "default"), rest @ ..] => {
                once(w.to_string()).chain(Self::modifiers(rest)).collect()
            }
            ["extern", abi, rest @ ..] => once(format!("extern {abi}"))
                .chain(Self::modifiers(rest))
                .collect(),
            ["extern"] => vec!["extern \"C\"".to_string()],
            [_, rest @ ..] => Self::modifiers(rest),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "decl.test.rs"]
mod tests;
