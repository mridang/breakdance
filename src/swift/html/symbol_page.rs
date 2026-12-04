//! One rendered DocC page read into an entry: its canonical path, declaration, badges, prose and
//! supertypes. A page that documents no symbol reads as nothing.

use super::badges::Badges;
use super::breadcrumb::Breadcrumb;
use super::declaration::Declaration;
use super::doc_path::DocPath;
use super::element::Element;
use super::eyebrow::Eyebrow;
use super::prose::Prose;
use super::relationships::Relationships;
use super::swift_sig::SwiftSig;
use super::url_key::UrlKey;
use crate::base::html::Entry;

/// The page of one symbol or module.
pub(super) struct SymbolPage<'a> {
    root: Element<'a>,
}

impl<'a> SymbolPage<'a> {
    const EYEBROW: &'static str = ".topictitle .eyebrow";
    const TITLE: &'static str = ".topictitle h1.title";
    const CANONICAL_URL: &'static str = "meta[property='og:url']";

    pub(super) fn new(root: Element<'a>) -> Self {
        Self { root }
    }

    /// The page's entry, or `None` for a page that does not document a symbol.
    pub(super) fn entry(&self) -> Option<Entry<SwiftSig>> {
        let eyebrow = Eyebrow::new(self.root.first(Self::EYEBROW)?.text());
        let title = self.root.first(Self::TITLE)?.text();
        let url = self
            .root
            .first(Self::CANONICAL_URL)?
            .attr("content")
            .and_then(UrlKey::parse)?;
        let path = DocPath::canonical(Breadcrumb::new(self.root).ancestors(), title);
        let declaration = Declaration::read(self.root);
        let kind = eyebrow.kind(path.is_nested(), &declaration)?;
        let generics = declaration.generics();
        let badges = Badges::new(self.root);
        let prose = Prose::new(self.root).docs();
        let supers = Relationships::new(self.root).supertypes();
        let bases: Vec<String> = supers.iter().map(|s| s.text.clone()).collect();
        let sig = SwiftSig {
            path: path.clone(),
            url,
            decl: declaration.into_fragments(),
            generics,
            platforms: badges.platforms(),
            deprecated: badges.deprecated(),
            requirement: badges.requirement(),
            supers,
        };
        let mut entry = Entry::new(kind, path.dotted(), vec![], sig);
        entry.name = path.name().to_string();
        entry.bases = bases;
        entry.docs = (!prose.is_empty()).then_some(prose);
        Some(entry)
    }
}
