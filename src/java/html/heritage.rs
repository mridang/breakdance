//! Supertypes of a class page and the record components of a record page.

use super::params::parse_params;
use super::split::{balanced, split_outside};
use super::text::{qtext, ty_text};
use crate::base::html::collapse_whitespace;
use crate::java::dump::JMember;
use scraper::ElementRef;

/// The supertypes of a type, from its `extends`/`implements`/`permits` text.
pub(crate) fn heritage(
    text: &str,
    kind: &str,
    qn: &str,
) -> (Option<String>, Vec<String>, Vec<String>) {
    let (rest, permits) = match text.split_once(" permits ") {
        Some((a, b)) => (a, split_outside(b, ',')),
        None => (text, Vec::new()),
    };
    let body = rest.trim();
    let (ext, imp) = match body.strip_prefix("extends ") {
        Some(b) => match b.split_once(" implements ") {
            Some((e, i)) => (e, i),
            None => (b, ""),
        },
        None => ("", body.strip_prefix("implements ").unwrap_or("")),
    };
    let ext: Vec<String> = split_outside(ext, ',').iter().map(|t| ty_text(t)).collect();
    let imp: Vec<String> = split_outside(imp, ',').iter().map(|t| ty_text(t)).collect();
    let permits = permits.iter().map(|t| ty_text(t)).collect();
    match kind {
        "INTERFACE" => (None, ext, permits),
        "ANNOTATION_TYPE" => (
            None,
            vec!["java.lang.annotation.Annotation".into()],
            permits,
        ),
        "ENUM" => (Some(format!("java.lang.Enum<{qn}>")), imp, permits),
        "RECORD" => (Some("java.lang.Record".into()), imp, permits),
        _ => (
            Some(
                ext.first()
                    .cloned()
                    .unwrap_or_else(|| "java.lang.Object".into()),
            ),
            imp,
            permits,
        ),
    }
}

/// The record components, from the parenthesised list after the name in the signature.
pub(crate) fn record_components(sig: ElementRef, name: ElementRef) -> Vec<JMember> {
    let whole = collapse_whitespace(&qtext(sig));
    let name = collapse_whitespace(&qtext(name));
    let Some(at) = whole.find(&name) else {
        return Vec::new();
    };
    let rest = whole[at + name.len()..].trim_start();
    let Some(inner) = balanced(rest) else {
        return Vec::new();
    };
    parse_params(inner)
        .0
        .into_iter()
        .map(|p| JMember {
            kind: "RECORD_COMPONENT".into(),
            name: p.name,
            modifiers: vec!["public".into()],
            ty: Some(p.ty),
            ..Default::default()
        })
        .collect()
}
