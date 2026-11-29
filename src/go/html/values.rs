//! Reads constant and variable declarations, including untyped constant detection.

use super::body::{body_lines, strip_comment};
use super::links::Links;
use super::qualify::qualify;
use super::scan::ident_prefix;
use crate::go::dump::ValueSpec;

pub(crate) fn untyped(value: &str) -> &'static str {
    let v = value.trim().trim_start_matches(['-', '+']).trim_start();
    if v.starts_with('"') || v.starts_with('`') {
        "untyped string"
    } else if v.starts_with('\'') {
        "untyped rune"
    } else if v == "true" || v == "false" {
        "untyped bool"
    } else if v.starts_with(|c: char| c.is_ascii_digit()) || v.starts_with(".5") {
        if v.contains('.') {
            "untyped float"
        } else {
            "untyped int"
        }
    } else {
        ""
    }
}

pub(crate) fn parse_values(
    decl: &str,
    doc: &str,
    vis: &str,
    own: &str,
    links: &Links,
) -> Vec<ValueSpec> {
    let d = decl.trim();
    let (kind, rest) = if let Some(r) = d.strip_prefix("const") {
        ("const", r)
    } else if let Some(r) = d.strip_prefix("var") {
        ("var", r)
    } else {
        return vec![];
    };
    let rest = rest.trim();
    let lines: Vec<String> = match rest.strip_prefix('(') {
        Some(g) => body_lines(g.trim_end().trim_end_matches(')')),
        None => vec![rest.to_string()],
    };
    let mut out = vec![];
    for line in lines {
        let line = strip_comment(&line);
        if line.is_empty() {
            continue;
        }
        let (left, value) = match line.split_once('=') {
            Some((l, v)) => (l.trim(), v.trim()),
            None => (line, ""),
        };
        let mut names = vec![];
        let mut rest = left;
        loop {
            let word = ident_prefix(rest);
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
        let ty = if rest.is_empty() {
            untyped(value).to_string()
        } else {
            qualify(rest, own, links, &[])
        };
        for n in names {
            out.push(ValueSpec {
                name: n,
                kind: kind.into(),
                ty: ty.clone(),
                value: value.to_string(),
                deprecated: String::new(),
                doc: doc.to_string(),
                visibility: vis.to_string(),
            });
        }
    }
    out
}
