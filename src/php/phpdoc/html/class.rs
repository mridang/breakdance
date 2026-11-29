//! The class page reader: the class article of a phpDocumentor HTML page, with its labels and the
//! constants, properties and methods of the page.

use super::anchors::*;
use super::members::*;
use super::method::*;
use super::property::*;
use super::select::*;
use anyhow::{Context, Result};
use scraper::{ElementRef, Html};
use serde_json::{Value, json};

/// The kind word of a class article: `class`, `interface`, `trait` or `enum`.
fn class_kind(art: &ElementRef) -> &'static str {
    ["class", "interface", "trait", "enum"]
        .into_iter()
        .find(|k| has(art, &format!("-{k}")))
        .unwrap_or("class")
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

/// Reads one class page into the BetterReflection-shaped JSON that the PHP JSON reader takes.
pub(crate) fn read_class(page: &str) -> Result<Value> {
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

    Ok(json!({
        "name": name,
        "kind": kind,
        "abstract": is_abstract,
        "final": is_final,
        "readonly": false,
        "file": file,
        "extends": null,
        "implements": [],
        "traits": [],
        "docComment": doc_comment(summary),
        "attributes": [],
        "deprecated": false,
        "backingType": null,
        "cases": [],
        "constants": constants,
        "properties": properties,
        "methods": methods,
    }))
}
