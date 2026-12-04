//! A class, interface or enum page: its own entry, its supertypes, its members and call signatures.

use super::call_signatures::CallSignatures;
use super::declaration::Declaration;
use super::element::Element;
use super::page_header::PageHeader;
use super::page_kind::PageKind;
use super::ts_sig::TsSig;
use crate::base::html::Entry;
use crate::model::Visibility;

/// A class, interface or enum page read through its declaration.
pub(crate) struct ClassPage<'a>(Declaration<'a>);

impl<'a> ClassPage<'a> {
    pub(crate) fn new(root: Element<'a>) -> Self {
        Self(Declaration(root))
    }

    /// A class or interface entry, with its supertypes and members; an interface also gets its
    /// call signatures.
    pub(crate) fn class(&self, p: &PageHeader) -> Vec<Entry<TsSig>> {
        let interface = p.kind == PageKind::Interface;
        let kind = if interface { "interface" } else { "class" };
        let mut e = self.0.page_entry(p, kind);
        if p.is_abstract {
            e.sig
                .place(p.parent(), Visibility::Public, vec!["abstract".into()]);
        }
        e.sig.sig.tparams = p.generics.clone();
        e.sig.supertypes = self.0.hierarchy().supertypes(&p.name);
        e.members = self.members(p);
        if interface {
            let calls = CallSignatures::new(self.0.signature());
            e.members.extend(calls.entries(p));
        }
        vec![e]
    }

    /// An enum entry with its members.
    pub(crate) fn enumeration(&self, p: &PageHeader) -> Vec<Entry<TsSig>> {
        let mut e = self.0.page_entry(p, "enum");
        e.members = self.members(p);
        vec![e]
    }

    /// Member sections in page order, then the index signatures of the page.
    fn members(&self, p: &PageHeader) -> Vec<Entry<TsSig>> {
        let instance = matches!(p.kind, PageKind::Class | PageKind::Interface);
        let mut out: Vec<Entry<TsSig>> = self
            .0
            .members()
            .iter()
            .flat_map(|m| m.entries(p, instance))
            .collect();
        out.extend(
            self.0
                .index_signatures()
                .iter()
                .filter_map(|li| li.entry(p)),
        );
        out
    }
}
