//! The class page of phpDocumentor HTML: the class article of one page, with its labels and the
//! constants, properties and methods of the page.

use super::article::Article;
use super::class_labels::ClassLabels;
use super::element::Element;
use super::found_in::FoundIn;
use super::member_kind::MemberKind;
use super::member_section::MemberSection;
use super::summary::Summary;
use crate::base::html::Page;
use crate::languages::php::input::{Class, ClassKind};
use anyhow::{Context, Result};

/// One class page: the page's root element, read for its class article and members.
pub(crate) struct ClassPage<'a> {
    root: Element<'a>,
}

impl<'a> ClassPage<'a> {
    const HEADER_LINK: &'static str = "a.headerlink";
    const SUMMARY: &'static str = "p.phpdocumentor-summary";
    const FOUND_IN: &'static str = "aside.phpdocumentor-element-found-in";

    pub(crate) fn new(page: &'a Page) -> Self {
        Self {
            root: Element::new(page.root()),
        }
    }

    /// Every article of the page, in document order.
    fn articles(&self) -> impl Iterator<Item = Article<'a>> {
        self.root.all("article").into_iter().map(Article::new)
    }

    /// Whether the page has a class, interface, trait or enum article.
    pub(crate) fn has_article(&self) -> bool {
        self.articles().any(|a| a.class_kind().is_some())
    }

    /// The class article and its kind: the first article with a class-like token.
    fn class_article(&self) -> Option<(Article<'a>, ClassKind)> {
        self.articles().find_map(|a| a.class_kind().map(|k| (a, k)))
    }

    /// The FQCN from the class's own heading anchor (`a.headerlink` to `classes/Ns-Cls.html#...`).
    /// PHP identifiers never contain `-`, so the dashed form maps back to `Ns\Cls` without loss.
    fn name(&self) -> Option<String> {
        self.root.all(Self::HEADER_LINK).iter().find_map(|a| {
            let href = a.attr("href")?;
            let rest = href.strip_prefix("classes/")?;
            let stem = rest.split('.').next()?;
            (!stem.is_empty()).then(|| stem.replace('-', "\\"))
        })
    }

    /// Reads the class and its constants, properties and methods.
    pub(crate) fn read(&self) -> Result<Class> {
        let name = self
            .name()
            .context("no classes/<Ns-Cls>.html heading anchor names the class")?;
        let (_, kind) = self
            .class_article()
            .context("no class article in the page")?;
        let labels = ClassLabels::read(&self.root);
        let file = FoundIn::new(self.root.first(Self::FOUND_IN)).file();
        let doc_comment = Summary::new(self.root.first(Self::SUMMARY)).doc_comment();

        let mut constants = vec![];
        let mut properties = vec![];
        let mut methods = vec![];
        for article in self.articles() {
            let member = MemberSection::new(article);
            match member.kind() {
                Some(MemberKind::Method) => methods.push(member.method(kind)?),
                Some(MemberKind::Property) => properties.push(member.property()?),
                Some(MemberKind::Constant) => constants.push(member.constant()?),
                None => {}
            }
        }

        Ok(Class {
            name,
            kind,
            is_abstract: labels.is_abstract,
            is_final: labels.is_final,
            file,
            doc_comment,
            constants,
            properties,
            methods,
        })
    }
}
