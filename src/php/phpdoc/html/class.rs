//! The class page reader: the class article of a phpDocumentor HTML page, with its labels and the
//! constants, properties and methods of the page.

use super::anchors::*;
use super::members::*;
use super::method::*;
use super::property::*;
use super::select::*;
use crate::php::input::{Class, ClassKind};
use anyhow::{Context, Result};
use scraper::{ElementRef, Html};

/// The kind of a class article, from its `class`, `interface`, `trait` or `enum` token.
fn class_kind(art: &ElementRef) -> ClassKind {
    [
        ("class", ClassKind::Class),
        ("interface", ClassKind::Interface),
        ("trait", ClassKind::Trait),
        ("enum", ClassKind::Enum),
    ]
    .into_iter()
    .find(|(k, _)| has(art, &format!("-{k}")))
    .map_or(ClassKind::Class, |(_, kind)| kind)
}

/// Whether the class is abstract and whether it is final, read from the labels above its first
/// member.
fn class_labels(doc: &Html) -> (bool, bool) {
    let mut is_abstract = false;
    let mut is_final = false;
    for node in doc.select(&sel("article, div.phpdocumentor-label")) {
        if node.value().name() == "article" && member_kind(&node).is_some() {
            break;
        }
        if node.value().name() == "div" {
            let flat: String = norm_text(node)
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .to_lowercase();
            is_abstract |= flat.contains("abstractyes");
            is_final |= flat.contains("finalyes");
        }
    }
    (is_abstract, is_final)
}

/// Reads one class page into the typed input of the PHP converter.
pub(crate) fn read_class(page: &str) -> Result<Class> {
    let doc = Html::parse_document(page);
    let name =
        page_fqcn(&doc).context("no classes/<Ns-Cls>.html heading anchor names the class")?;
    let article = sel("article");
    let class_art = doc
        .select(&article)
        .find(|a| {
            ["-class", "-interface", "-trait", "-enum"]
                .iter()
                .any(|t| has(a, t))
        })
        .context("no class article in the page")?;
    let kind = class_kind(&class_art);
    let (is_abstract, is_final) = class_labels(&doc);
    let summary = doc.select(&sel("p.phpdocumentor-summary")).next();
    let (file, _) = found_in(
        doc.select(&sel("aside.phpdocumentor-element-found-in"))
            .next(),
    );

    let mut constants = vec![];
    let mut properties = vec![];
    let mut methods = vec![];
    for m in doc.select(&article) {
        match member_kind(&m) {
            Some("method") => methods.push(method_value(&m, kind)?),
            Some("property") => properties.push(property_value(&m)?),
            Some(_) => constants.push(constant_value(&m)?),
            None => {}
        }
    }

    Ok(Class {
        name,
        kind,
        is_abstract,
        is_final,
        file,
        doc_comment: doc_comment(summary),
        constants,
        properties,
        methods,
    })
}
