//! A constant or variable declaration, read into one value spec for each name it declares.

use super::body::Body;
use super::code::Code;
use super::context::Context;
use crate::languages::go::dump::ValueSpec;

/// One const or var declaration with its docstring, read against its package.
pub struct ValueDecl<'a> {
    pub text: &'a str,
    pub doc: &'a str,
    pub ctx: &'a Context<'a>,
}

impl ValueDecl<'_> {
    /// One spec for each name in the declaration, in order; other text yields none.
    pub fn specs(&self) -> Vec<ValueSpec> {
        let d = self.text.trim();
        let (kind, rest) = if let Some(r) = d.strip_prefix("const") {
            ("const", r.trim())
        } else if let Some(r) = d.strip_prefix("var") {
            ("var", r.trim())
        } else {
            return vec![];
        };
        let lines: Vec<String> = match rest.strip_prefix('(') {
            Some(g) => Body(g.trim_end().trim_end_matches(')')).lines(),
            None => vec![rest.to_string()],
        };
        let mut out = vec![];
        for line in lines {
            let line = Body::strip_comment(&line);
            if line.is_empty() {
                continue;
            }
            let (left, value) = match line.split_once('=') {
                Some((l, v)) => (l.trim(), v.trim()),
                None => (line, ""),
            };
            let (names, rest) = Self::names(left);
            let ty = if rest.is_empty() {
                Self::untyped(value).to_string()
            } else {
                self.ctx.qualify(rest, &[])
            };
            for n in names {
                out.push(ValueSpec {
                    name: n,
                    kind: kind.into(),
                    ty: ty.clone(),
                    value: value.to_string(),
                    deprecated: String::new(),
                    doc: self.doc.to_string(),
                    visibility: self.ctx.vis.as_str().to_string(),
                });
            }
        }
        out
    }

    /// The comma-separated names at the start of a declaration line, and the text after them.
    fn names(left: &str) -> (Vec<String>, &str) {
        let mut names = vec![];
        let mut rest = left;
        loop {
            let word = Code(rest).ident_prefix();
            if word.is_empty() {
                break;
            }
            names.push(word.to_string());
            rest = rest[word.len()..].trim_start();
            match rest.strip_prefix(',') {
                Some(r) => rest = r.trim_start(),
                None => break,
            }
        }
        (names, rest)
    }

    /// The untyped kind of a constant value, or empty when the value has no untyped literal form.
    fn untyped(value: &str) -> &'static str {
        let v = value.trim().trim_start_matches(['-', '+']).trim_start();
        let number = v.starts_with(|c: char| c.is_ascii_digit()) || v.starts_with(".5");
        if v.starts_with(['"', '`']) {
            "untyped string"
        } else if v.starts_with('\'') {
            "untyped rune"
        } else if v == "true" || v == "false" {
            "untyped bool"
        } else if number && v.contains('.') {
            "untyped float"
        } else if number {
            "untyped int"
        } else {
            ""
        }
    }
}
