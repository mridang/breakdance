//! The file page of phpDocumentor HTML (`files/<name>.html`): the namespace-level functions it
//! documents.

use super::article::Article;
use super::element::Element;
use super::function_section::FunctionSection;
use crate::base::html::Page;
use crate::languages::php::input::Method;
use anyhow::Result;

/// One file page: the page's root element, read for its functions.
pub(crate) struct FilePage<'a> {
    root: Element<'a>,
}

impl<'a> FilePage<'a> {
    pub(crate) fn new(page: &'a Page) -> Self {
        Self {
            root: Element::new(page.root()),
        }
    }

    /// Whether the page is a file page, which may hold no function.
    pub(crate) fn has_article(&self) -> bool {
        self.articles().any(|a| a.is_file())
    }

    /// The namespace-level functions of the page. Each function is an article with the
    /// `-function` token.
    pub(crate) fn functions(&self) -> Result<Vec<Method>> {
        self.articles()
            .filter(|a| a.is_function())
            .map(|a| FunctionSection::new(a).read())
            .collect()
    }

    fn articles(&self) -> impl Iterator<Item = Article<'a>> {
        self.root.all("article").into_iter().map(Article::new)
    }
}
