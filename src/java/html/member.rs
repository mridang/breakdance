//! One declared member of a class page, from its `section.detail`.

use super::block::doc_comment;
use super::constants::constant_literal;
use super::docs::docs_of;
use super::modifiers::{implicit_modifiers, ordered};
use super::params::{name_type_params, parse_params};
use super::split::{split_annotations, split_outside};
use super::text::{qtext, sel, ty_text, words};
use crate::base::html::{Source, collapse_whitespace};
use crate::java::dump::JMember;
use scraper::ElementRef;
use std::collections::BTreeMap;

/// One declared member, from its `section.detail`. The owner decides implicit modifiers.
pub(crate) fn member(
    detail: ElementRef,
    kind: &str,
    owner: (&str, &str),
    consts: &BTreeMap<String, (String, String)>,
) -> Option<JMember> {
    let sig = detail.select(&sel("div.member-signature")).next()?;
    let part = |c: &str| sig.select(&sel(c)).next();
    let name = part("span.element-name")
        .map(|e| Source::Text.read(e))
        .unwrap_or_default();
    let mut modifiers = part("span.modifiers")
        .map(|m| words(&Source::Text.read(m)))
        .unwrap_or_default();
    let annotations = part("span.annotations")
        .map(|a| split_annotations(&collapse_whitespace(&qtext(a))))
        .unwrap_or_default();
    let type_parameters = part("span.type-parameters")
        .map(|t| name_type_params(&collapse_whitespace(&qtext(t))))
        .unwrap_or_default();
    let ret = part("span.return-type").map(|r| ty_text(&qtext(r)));
    let (parameters, var_args) = part("span.parameters")
        .map(|p| {
            let t = collapse_whitespace(&qtext(p));
            let inner = t
                .strip_prefix('(')
                .and_then(|x| x.strip_suffix(')'))
                .unwrap_or(t.as_str());
            parse_params(inner)
        })
        .unwrap_or_default();
    let throws = part("span.exceptions")
        .map(|x| {
            split_outside(&collapse_whitespace(&qtext(x)), ',')
                .iter()
                .map(|t| ty_text(t))
                .collect()
        })
        .unwrap_or_default();
    let docs = docs_of(detail);
    let (owner_kind, owner_qn) = owner;
    let interface = matches!(owner_kind, "INTERFACE" | "ANNOTATION_TYPE");
    implicit_modifiers(kind, interface, &mut modifiers);
    let constant_value = if kind == "FIELD" {
        consts
            .get(&format!("{owner_qn}.{name}"))
            .map(|(ty, raw)| constant_literal(ty, raw))
    } else {
        None
    };
    let (name, return_type, ty) = match kind {
        "CONSTRUCTOR" => ("<init>".to_string(), Some("void".to_string()), None),
        "METHOD" => (name, ret, None),
        _ => (name, None, ret),
    };
    Some(JMember {
        kind: kind.into(),
        name,
        modifiers: ordered(modifiers),
        annotations,
        deprecated: docs.deprecated,
        doc: doc_comment(&docs),
        type_parameters,
        return_type,
        var_args,
        default_value: docs.default.clone(),
        parameters,
        throws,
        ty,
        constant_value,
    })
}
