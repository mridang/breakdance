//! The file page of phpDocumentor HTML (`files/<name>.html`): the namespace-level functions it
//! documents.

use crate::base::html::{Node, Page};
use crate::languages::php::article::Article;
use crate::languages::php::model::{Method, Ty};
use anyhow::{Context, Result};

/// The articles of the page, each a declaration or the file itself.
const ARTICLE: &str = "article";

/// One file page: the page's root element, read for its functions.
pub(crate) struct FilePage<'a> {
    /// The root element of the page.
    root: Node<'a>,
}

impl<'a> FilePage<'a> {
    /// Wraps the root of a parsed page.
    pub(crate) fn new(page: &'a Page) -> Self {
        Self {
            root: Node(page.root()),
        }
    }

    /// Every article of the page, in document order.
    fn articles(&self) -> impl Iterator<Item = Article<'a>> {
        self.root.all(ARTICLE).into_iter().map(Article::new)
    }

    /// Whether the page is a file page, which may hold no function.
    pub(crate) fn has_article(&self) -> bool {
        self.articles().any(|a| a.is_file())
    }

    /// The namespace-level functions of the page, in document order. Each function is an article
    /// with the `-function` token.
    pub(crate) fn functions(&self) -> Result<Vec<Method>> {
        self.articles()
            .filter(|a| a.is_function())
            .map(function)
            .collect()
    }
}

/// The namespace of a function, from its heading link `namespaces/<slug>.html#...`. The global
/// namespace is the slug `default` and is read as empty. The slug is lower case, with `-` for a
/// backslash. Without this, functions of one short name in two namespaces collapse.
fn namespace(article: Article<'_>) -> Option<String> {
    let href = article.header_link()?.attr("href")?;
    let slug = href.strip_prefix("namespaces/")?.split(".html").next()?;
    Some(match slug {
        "default" => String::new(),
        slug => slug.replace('-', "\\"),
    })
}

/// One function, named with its namespace. phpDocumentor prints `mixed` for a function with no
/// declared return type, so `mixed` is read as no declared type.
fn function(article: Article<'_>) -> Result<Method> {
    let short = article.name().context("function without a name")?;
    let name = match namespace(article) {
        Some(ns) if !ns.is_empty() => format!("{ns}\\{short}"),
        _ => short,
    };
    let sig = article.signature();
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
        doc_comment: article.summary().doc_comment(),
        deprecated: article.labelled_deprecated(),
        line: article.found_in().line(),
    })
}
