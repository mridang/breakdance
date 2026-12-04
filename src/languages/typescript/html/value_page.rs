//! A variable, constant or type alias page: the entry takes the type and value it prints.

use super::declaration::Declaration;
use super::element::Element;
use super::object::Object;
use super::page_header::PageHeader;
use super::page_kind::PageKind;
use super::sig_text::SigText;
use super::ts_sig::TsSig;
use crate::base::html::Entry;

/// A value page read through its declaration.
pub(crate) struct ValuePage<'a>(Declaration<'a>);

impl<'a> ValuePage<'a> {
    pub(crate) fn new(root: Element<'a>) -> Self {
        Self(Declaration(root))
    }

    /// The page's entry, or a note when its declaration signature is missing.
    pub(crate) fn entries(&self, p: &PageHeader) -> Vec<Entry<TsSig>> {
        let Some(sig_el) = self.0.signature() else {
            return vec![Object::note(&p.id, "page has no declaration signature")];
        };
        let kind = match p.kind {
            PageKind::Variable if p.is_const => "constant",
            PageKind::Variable => "variable",
            _ => "type_alias",
        };
        let mut e = self.0.page_entry(p, kind);
        e.sig.sig = SigText::parse(&sig_el.text());
        e.sig.sig.tparams = p.generics.clone();
        vec![e]
    }
}
