//! One TypeDoc page as a page object: its package, comments, aside, signature and listed sections.

use super::doc_text::DocText;
use super::element::Element;
use super::hierarchy::Hierarchy;
use super::index_signature::IndexSignature;
use super::member_section::MemberSection;
use super::object::Object;
use super::page_header::PageHeader;
use super::signature_slot::SignatureSlot;
use super::sources_aside::SourcesAside;
use super::ts_sig::TsSig;
use crate::base::html::Entry;

/// The page's root element, read for what every declaration page lists.
pub(crate) struct Declaration<'a>(pub(crate) Element<'a>);

impl<'a> Declaration<'a> {
    const PACKAGE: &'static str = "a.title";
    const COMMENTS: &'static str = "div.col-content div.tsd-comment.tsd-typography";
    const ASIDE: &'static str = "div.col-content aside.tsd-sources";
    const SIGNATURE: &'static str = "div.col-content > div.tsd-signature";
    const OVERLOADS: &'static str = "div.col-content ul.tsd-signatures > li";
    const MEMBERS: &'static str = "section.tsd-member";
    const INDEX_SIGNATURES: &'static str = "li.tsd-index-signature";

    /// The package title, on the page's link to its package.
    pub(crate) fn package(&self) -> Option<String> {
        self.0.one(Self::PACKAGE).map(|e| e.text())
    }

    /// The page's own doc comment blocks, not a member's.
    pub(crate) fn comments(&self) -> Vec<Element<'a>> {
        self.outside_members(Self::COMMENTS)
    }

    /// The page's own sources aside, not a member's.
    pub(crate) fn aside(&self) -> Option<SourcesAside<'a>> {
        self.outside_members(Self::ASIDE)
            .first()
            .copied()
            .map(SourcesAside::new)
    }

    /// The matches of `css` that sit outside the member sections.
    fn outside_members(&self, css: &str) -> Vec<Element<'a>> {
        self.0
            .select(css)
            .into_iter()
            .filter(|c| !c.in_member())
            .collect()
    }

    /// The page's declaration signature, the first one outside the member sections.
    pub(crate) fn signature(&self) -> Option<Element<'a>> {
        self.0.one(Self::SIGNATURE)
    }

    /// Each overload of a function page, with the element that holds its description.
    pub(crate) fn overloads(&self) -> Vec<SignatureSlot<'a>> {
        self.0
            .select(Self::OVERLOADS)
            .into_iter()
            .filter_map(|li| {
                li.child("div", Some("tsd-signature"))
                    .map(|sig| SignatureSlot::new(li, sig))
            })
            .collect()
    }

    /// The member sections of the page, in page order.
    pub(crate) fn members(&self) -> Vec<MemberSection<'a>> {
        self.each(Self::MEMBERS, MemberSection::new)
    }

    /// The index signatures the page lists.
    pub(crate) fn index_signatures(&self) -> Vec<IndexSignature<'a>> {
        self.each(Self::INDEX_SIGNATURES, IndexSignature::new)
    }

    /// Every match of `css`, each read by `make`.
    fn each<T>(&self, css: &str, make: impl Fn(Element<'a>) -> T) -> Vec<T> {
        self.0.select(css).into_iter().map(make).collect()
    }

    /// The supertypes the page's hierarchy and panels list.
    pub(crate) fn hierarchy(&self) -> Hierarchy<'a> {
        Hierarchy::new(self.0)
    }

    /// The page's own entry, with its doc comment and location.
    pub(crate) fn page_entry(&self, p: &PageHeader, kind: &'static str) -> Entry<TsSig> {
        let doc = DocText::read(&self.comments(), &p.labels);
        let location = self.aside().and_then(|a| a.location());
        Object::page(kind, p, &doc, location)
    }
}
