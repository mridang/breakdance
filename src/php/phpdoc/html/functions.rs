//! Namespace-level functions and the class-article test of a phpDocumentor HTML page.

use anyhow::{Context, Result};
use scraper::Html;

use super::anchors::*;
use super::params::*;
use super::select::*;
use super::types::*;
use crate::php::input::Method;

/// True when the page has a class, interface, trait or enum article.
pub(crate) fn has_class_article(page: &str) -> bool {
    let doc = Html::parse_document(page);
    doc.select(&sel("article")).any(|a| {
        ["-class", "-interface", "-trait", "-enum"]
            .iter()
            .any(|t| has(&a, t))
    })
}

/// True when the page is a phpDocumentor file page (`files/<name>.html`), which may hold no
/// function.
pub(crate) fn has_file_article(page: &str) -> bool {
    let doc = Html::parse_document(page);
    doc.select(&sel("article")).any(|a| has(&a, "-file"))
}

/// Namespace-level functions of a phpDocumentor file page (`files/<name>.html`). Each function is
/// an article with the `-function` token. phpDocumentor prints `mixed` for a function with no
/// declared return type, so `mixed` is read as no declared type.
pub(crate) fn read_functions(page: &str) -> Result<Vec<Method>> {
    let doc = Html::parse_document(page);
    let mut functions = vec![];
    for art in doc.select(&sel("article")) {
        if !has(&art, "-function") {
            continue;
        }
        let sig = art.select(&sel("code.phpdocumentor-signature")).next();
        let name = sig
            .and_then(|s| {
                s.select(&sel(".phpdocumentor-signature__name"))
                    .next()
                    .map(norm_text)
            })
            .or_else(|| {
                art.select(&sel(".phpdocumentor-element__name"))
                    .next()
                    .map(norm_text)
            })
            .context("function without a name")?;
        let name = match namespace_of(&art) {
            Some(ns) if !ns.is_empty() => format!("{ns}\\{name}"),
            _ => name,
        };
        let ret = sig
            .and_then(|s| {
                s.select(&sel(".phpdocumentor-signature__response_type"))
                    .next()
            })
            .map(type_text)
            .filter(|t| t != "mixed")
            .and_then(|t| ty(&t));
        let sum = art.select(&sel("p.phpdocumentor-summary")).next();
        let (_, line) = found_in(
            art.select(&sel("aside.phpdocumentor-element-found-in"))
                .next(),
        );
        let deprecated = art
            .select(&sel(".phpdocumentor-label"))
            .any(|l| norm_text(l).to_lowercase().contains("deprecated"));
        functions.push(Method {
            name,
            visibility: String::new(),
            is_static: false,
            is_abstract: false,
            is_final: false,
            return_type: ret,
            parameters: params_of(sig),
            doc_comment: doc_comment(sum),
            deprecated,
            line,
        });
    }
    Ok(functions)
}
