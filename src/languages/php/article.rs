//! The `article` elements of a phpDocumentor page: a class, a member, a function or a file. An
//! article's kind is its token (`-class`, `-method`, `-function`, ...), and its parts (signature,
//! summary, `found in` aside) are read through the objects here.

use crate::base::html::Node;
use crate::languages::php::model::ClassKind;
use crate::languages::php::signature::Signature;

/// An article element of a phpDocumentor page.
#[derive(Clone, Copy)]
pub(crate) struct Article<'a>(Node<'a>);

impl<'a> Article<'a> {
    /// The signature block of a declaration.
    const SIGNATURE: &'static str = "code.phpdocumentor-signature";
    /// The heading of a declaration that has no signature block.
    const ELEMENT_NAME: &'static str = ".phpdocumentor-element__name";
    /// The docblock summary.
    const SUMMARY: &'static str = "p.phpdocumentor-summary";
    /// The `found in` aside that gives the file and line.
    const FOUND_IN: &'static str = "aside.phpdocumentor-element-found-in";
    /// The heading link, which names the article's own anchor.
    const HEADER_LINK: &'static str = "a.headerlink";
    /// The labels of a declaration, such as `Deprecated`.
    const LABEL: &'static str = ".phpdocumentor-label";
    /// The class-like tokens and the kind each one stands for.
    const CLASS_KINDS: [(&'static str, ClassKind); 4] = [
        ("class", ClassKind::Class),
        ("interface", ClassKind::Interface),
        ("trait", ClassKind::Trait),
        ("enum", ClassKind::Enum),
    ];

    /// Wraps an article element.
    pub(crate) fn new(element: Node<'a>) -> Self {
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

    /// Whether the article is a namespace-level function.
    pub(crate) fn is_function(&self) -> bool {
        self.has_token("function")
    }

    /// Whether the article is a file.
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
    pub(crate) fn header_link(&self) -> Option<Node<'a>> {
        self.0.first(Self::HEADER_LINK)
    }

    /// Whether the article has a `deprecated` label.
    pub(crate) fn labelled_deprecated(&self) -> bool {
        self.0
            .all(Self::LABEL)
            .iter()
            .any(|l| l.text().to_lowercase().contains("deprecated"))
    }

    /// Whether the article carries the bare class token `deprecated` (not `-deprecated`).
    pub(crate) fn token_deprecated(&self) -> bool {
        self.0.has_class("deprecated")
    }

    /// The member kind of the article, when it is a method, property or constant.
    pub(crate) fn member_kind(&self) -> Option<MemberKind> {
        [
            ("method", MemberKind::Method),
            ("property", MemberKind::Property),
            ("constant", MemberKind::Constant),
        ]
        .into_iter()
        .find(|(token, _)| self.has_token(token))
        .map(|(_, kind)| kind)
    }

    /// The visibility from the `-public`, `-protected` or `-private` token, `public` when none.
    pub(crate) fn visibility(&self) -> &'static str {
        ["public", "protected", "private"]
            .into_iter()
            .find(|v| self.has_token(v))
            .unwrap_or("public")
    }
}

/// The kind of a member article of a class page: a method, a property or a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MemberKind {
    /// A method, from its `-method` token.
    Method,
    /// A property, from its `-property` token.
    Property,
    /// A class constant, from its `-constant` token.
    Constant,
}

/// The docblock summary of a page or article: the text the page shows as its summary.
pub(crate) struct Summary<'a>(Option<Node<'a>>);

impl<'a> Summary<'a> {
    /// Wraps the summary element, when the page has one.
    pub(crate) fn new(element: Option<Node<'a>>) -> Self {
        Self(element)
    }

    /// The summary as a docblock string, or `None` when the summary is missing or empty.
    pub(crate) fn doc_comment(&self) -> Option<String> {
        self.0
            .as_ref()
            .map(|e| e.text())
            .filter(|s| !s.is_empty())
            .map(|s| format!("/** {s} */"))
    }
}

/// The `found in` aside of an article or of a class page: the file and line of a declaration.
pub(crate) struct FoundIn<'a>(Option<Node<'a>>);

impl<'a> FoundIn<'a> {
    /// The file link inside the aside, whose `title` holds the file path.
    const FILE: &'static str = ".phpdocumentor-element-found-in__file";
    /// The line inside the aside.
    const LINE: &'static str = ".phpdocumentor-element-found-in__line";

    /// Wraps the aside element, when the page has one.
    pub(crate) fn new(element: Option<Node<'a>>) -> Self {
        Self(element)
    }

    /// The file the declaration is in, from the `title` of its file link.
    pub(crate) fn file(&self) -> Option<String> {
        self.0
            .as_ref()?
            .first(Self::FILE)?
            .attr("title")
            .map(str::to_string)
    }

    /// The line the declaration starts on.
    pub(crate) fn line(&self) -> Option<u64> {
        self.0
            .as_ref()?
            .first(Self::LINE)?
            .text()
            .parse::<u64>()
            .ok()
    }
}
