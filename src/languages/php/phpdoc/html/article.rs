//! One `article` of a phpDocumentor page: a class, a member, a function or a file. The article's
//! kind is its token (`-class`, `-method`, `-function`, ...).

use super::element::Element;
use super::found_in::FoundIn;
use super::member_kind::MemberKind;
use super::signature::Signature;
use super::summary::Summary;
use crate::languages::php::input::ClassKind;

/// An article element of a phpDocumentor page.
#[derive(Clone, Copy)]
pub(crate) struct Article<'a>(Element<'a>);

impl<'a> Article<'a> {
    const SIGNATURE: &'static str = "code.phpdocumentor-signature";
    const ELEMENT_NAME: &'static str = ".phpdocumentor-element__name";
    const SUMMARY: &'static str = "p.phpdocumentor-summary";
    const FOUND_IN: &'static str = "aside.phpdocumentor-element-found-in";
    const HEADER_LINK: &'static str = "a.headerlink";
    const CLASS_KINDS: [(&'static str, ClassKind); 4] = [
        ("class", ClassKind::Class),
        ("interface", ClassKind::Interface),
        ("trait", ClassKind::Trait),
        ("enum", ClassKind::Enum),
    ];

    pub(crate) fn new(element: Element<'a>) -> Self {
        Self(element)
    }

    /// Whether the article carries the token `-<kind>`.
    pub(crate) fn has_token(&self, kind: &str) -> bool {
        self.0.has_class(&format!("-{kind}"))
    }

    /// The class-like kind of the article, from its `-class`, `-interface`, `-trait` or `-enum`
    /// token, or `None` when it has none of them.
    pub(crate) fn class_kind(&self) -> Option<ClassKind> {
        Self::CLASS_KINDS
            .into_iter()
            .find(|(token, _)| self.has_token(token))
            .map(|(_, kind)| kind)
    }

    pub(crate) fn is_function(&self) -> bool {
        self.has_token("function")
    }

    pub(crate) fn is_file(&self) -> bool {
        self.has_token("file")
    }

    /// The `code.phpdocumentor-signature` block of the article, when it has one.
    pub(crate) fn signature(&self) -> Signature<'a> {
        Signature::new(self.0.first(Self::SIGNATURE))
    }

    /// The name of the declaration: its signature's name, or the heading when that is missing.
    pub(crate) fn name(&self) -> Option<String> {
        self.signature()
            .name()
            .or_else(|| self.0.first(Self::ELEMENT_NAME).map(|n| n.text()))
    }

    /// The docblock summary of the article.
    pub(crate) fn summary(&self) -> Summary<'a> {
        Summary::new(self.0.first(Self::SUMMARY))
    }

    /// The `found in` aside of the article.
    pub(crate) fn found_in(&self) -> FoundIn<'a> {
        FoundIn::new(self.0.first(Self::FOUND_IN))
    }

    /// The heading link of the article, which names its own anchor.
    pub(crate) fn header_link(&self) -> Option<Element<'a>> {
        self.0.first(Self::HEADER_LINK)
    }

    /// Whether the article has a `deprecated` label.
    pub(crate) fn labelled_deprecated(&self) -> bool {
        self.0
            .all(".phpdocumentor-label")
            .iter()
            .any(|l| l.text().to_lowercase().contains("deprecated"))
    }

    /// Whether the article carries the bare class token `deprecated` (not `-deprecated`).
    pub(crate) fn token_deprecated(&self) -> bool {
        self.0.has_class("deprecated")
    }

    /// The member kind of the article, when it is a method, property or constant.
    pub(crate) fn member_kind(&self) -> Option<MemberKind> {
        MemberKind::of(self)
    }
}
