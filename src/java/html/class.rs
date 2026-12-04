//! One class page, read into a class record with its members.

use super::block::doc_comment;
use super::detail::detail_kind;
use super::docs::docs_of;
use super::heritage::{heritage, record_components};
use super::member::member;
use super::modifiers::{class_implicit_modifiers, ordered};
use super::names::{kind_of, package_of};
use super::params::name_type_params;
use super::split::split_annotations;
use super::text::{qtext, sel, words};
use crate::base::html::{Source, collapse_whitespace};
use crate::java::dump::{JMember, JType};
use scraper::ElementRef;
use std::collections::BTreeMap;

/// One class page, or None when the page is not a class page.
pub(crate) fn class_page(
    doc: ElementRef,
    consts: &BTreeMap<String, (String, String)>,
) -> Option<JType> {
    let sig = doc.select(&sel("div.type-signature")).next()?;
    let title = doc
        .select(&sel("div.header h1"))
        .next()?
        .value()
        .attr("title")?;
    let simple = title.split_whitespace().next_back()?.to_string();
    let kind = kind_of(title);
    let package = package_of(doc);
    let qn = if package.is_empty() {
        simple.clone()
    } else {
        format!("{package}.{simple}")
    };
    let scope = doc
        .select(&sel("section.class-description"))
        .next()
        .unwrap_or_else(|| doc);
    let nested = scope
        .select(&sel("dl.notes dt"))
        .any(|dt| Source::Text.read(dt).starts_with("Enclosing"));
    let nesting = if nested { "MEMBER" } else { "TOP_LEVEL" };

    let name_el = sig.select(&sel("span.element-name")).next()?;
    let mut modifiers: Vec<String> = sig
        .select(&sel("span.modifiers"))
        .next()
        .map(|m| words(&Source::Text.read(m)))
        .unwrap_or_default()
        .into_iter()
        .filter(|w| {
            !matches!(
                w.as_str(),
                "class" | "interface" | "enum" | "record" | "@interface"
            )
        })
        .collect();
    class_implicit_modifiers(kind, nested, &mut modifiers);
    let annotations = sig
        .select(&sel("span.annotations"))
        .next()
        .map(|a| split_annotations(&collapse_whitespace(&qtext(a))))
        .unwrap_or_default();
    let heritage_text = sig
        .select(&sel("span.extends-implements"))
        .next()
        .map(|e| collapse_whitespace(&qtext(e)))
        .unwrap_or_default();
    let (superclass, interfaces, permits) = heritage(&heritage_text, kind, &qn);

    let docs = docs_of(scope);
    let mut members: Vec<JMember> = Vec::new();
    if kind == "RECORD" {
        members.extend(record_components(sig, name_el));
    }
    for detail in doc.select(&sel("section.detail")) {
        let Some(mk) = detail_kind(detail) else {
            continue;
        };
        if let Some(m) = member(detail, mk, (kind, &qn), consts) {
            members.push(m);
        }
    }
    let type_parameters = name_type_params(&collapse_whitespace(&qtext(name_el)));
    Some(JType {
        kind: kind.into(),
        qualified_name: qn.clone(),
        nesting: nesting.into(),
        modifiers: ordered(modifiers),
        annotations,
        deprecated: docs.deprecated,
        doc: doc_comment(&docs),
        type_parameters,
        superclass,
        interfaces,
        permits,
        members,
    })
}
