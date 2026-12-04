//! The base types and implemented interfaces listed in the header of a type page.

use super::region::Region;
use super::type_text::TypeText;

/// The inheritance and implementation lists of a type page.
pub(crate) struct Inheritance<'a> {
    article: Region<'a>,
}

impl<'a> Inheritance<'a> {
    const BASES: &'static str = "div.inheritance > div";
    const IMPLEMENTS: &'static str = "div.implements > div";
    const XREF: &'static str = "span.xref";

    pub(crate) fn new(article: Region<'a>) -> Self {
        Self { article }
    }

    /// The base types, root first. The list stops at the type itself, a linked type.
    pub(crate) fn bases(&self, links: &super::links::Links) -> Vec<String> {
        let mut bases = vec![];
        for d in self.article.all(Self::BASES) {
            if Region(d).first(Self::XREF).is_some() {
                break;
            }
            bases.push(TypeText::uid(&Region(d).text(), links, &[]));
        }
        bases
    }

    /// The implemented interfaces, as uids.
    pub(crate) fn implements(&self, links: &super::links::Links) -> Vec<String> {
        self.article
            .all(Self::IMPLEMENTS)
            .into_iter()
            .map(|d| TypeText::uid(&Region(d).text(), links, &[]))
            .collect()
    }
}
