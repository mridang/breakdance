//! Reads the docs, annotation names and deprecation of a declaration from its dump object.

use super::helpers::{Obj, b};
use crate::model::*;

pub(super) fn strip_docs(d: &str) -> Option<String> {
    let lines: Vec<String> = d
        .lines()
        .map(|l| {
            let l = l.trim_start();
            if let Some(r) = l.strip_prefix("///") {
                r.strip_prefix(' ').unwrap_or(r).to_string()
            } else {
                l.trim_start_matches("/**")
                    .trim_end_matches("*/")
                    .trim_start_matches('*')
                    .trim()
                    .to_string()
            }
        })
        .collect();
    let t = lines.join("\n").trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

pub(super) fn ann_name(a: &str) -> &str {
    let n = a.split('(').next().unwrap_or(a).trim();
    n.rsplit('.').next().unwrap_or(n)
}

fn string_literal(src: &str) -> Option<String> {
    let src = src.trim().trim_start_matches("message:").trim();
    let src = src.strip_prefix('r').unwrap_or(src);
    let q = src.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let rest = &src[1..];
    let end = rest.find(q)?;
    Some(rest[..end].to_string())
}

pub(super) fn deprecation(o: &Obj, anns: &[String]) -> Option<Deprecation> {
    let ann = anns
        .iter()
        .find(|a| ann_name(a) == "Deprecated" || *a == "deprecated");
    if !b(o, "deprecated") && ann.is_none() {
        return None;
    }
    let message = ann.and_then(|a| a.find('(').and_then(|i| string_literal(&a[i + 1..])));
    Some(Deprecation {
        message,
        since: None,
        for_removal: false,
    })
}
