//! One namespace-level function of a file page, read into a method value with no visibility.

use super::article::Article;
use crate::languages::php::input::{Method, Ty};
use anyhow::{Context, Result};

/// One function article of a file page.
pub(crate) struct FunctionSection<'a>(Article<'a>);

impl<'a> FunctionSection<'a> {
    pub(crate) fn new(article: Article<'a>) -> Self {
        Self(article)
    }

    /// The namespace of the function, from its heading link `namespaces/<slug>.html#...`. The
    /// global namespace is the slug `default` and is read as empty. The slug is lower case, with
    /// `-` for a backslash. Without this, functions of one short name in two namespaces collapse.
    fn namespace(&self) -> Option<String> {
        let href = self.0.header_link()?.attr("href")?;
        let slug = href.strip_prefix("namespaces/")?.split(".html").next()?;
        Some(match slug {
            "default" => String::new(),
            slug => slug.replace('-', "\\"),
        })
    }

    /// The function, named with its namespace. phpDocumentor prints `mixed` for a function with no
    /// declared return type, so `mixed` is read as no declared type.
    pub(crate) fn read(&self) -> Result<Method> {
        let short = self.0.name().context("function without a name")?;
        let name = match self.namespace() {
            Some(ns) if !ns.is_empty() => format!("{ns}\\{short}"),
            _ => short,
        };
        let sig = self.0.signature();
        let return_type = sig
            .response_type()
            .map(|t| t.text())
            .filter(|t| t != "mixed")
            .and_then(|t| Ty::from_text(&t));
        Ok(Method {
            name,
            visibility: String::new(),
            is_static: false,
            is_abstract: false,
            is_final: false,
            return_type,
            parameters: sig.params(),
            doc_comment: self.0.summary().doc_comment(),
            deprecated: self.0.labelled_deprecated(),
            line: self.0.found_in().line(),
        })
    }
}
