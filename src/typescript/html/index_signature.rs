//! An index signature such as `[key: string]: T` that an interface or class page lists.

use super::element::Element;
use super::object::Object;
use super::page_header::PageHeader;
use super::sig_text::SigText;
use super::ts_sig::TsSig;
use crate::base::html::Entry;

/// One `li.tsd-index-signature` item of a page.
pub(crate) struct IndexSignature<'a>(Element<'a>);

impl<'a> IndexSignature<'a> {
    pub(crate) fn new(item: Element<'a>) -> Self {
        Self(item)
    }

    /// An index signature, or a note when it has no key. Nothing when it has no signature text.
    pub(crate) fn entry(&self, p: &PageHeader) -> Option<Entry<TsSig>> {
        let sig_el = self.0.child("div", Some("tsd-signature"))?;
        let sig = SigText::parse(&sig_el.text());
        let Some(key) = sig.index_key.clone() else {
            return Some(Object::note(&p.id, "index signature without a key"));
        };
        let key_type = key
            .split_once(':')
            .map(|(_, t)| t.trim().replace(' ', ""))
            .unwrap_or_else(|| "any".into());
        let path = format!("{}#[{key_type}]", p.id);
        let mut e = Object::named(
            "index_signature",
            &format!("[{key}]"),
            path,
            vec![],
            TsSig::default(),
        );
        e.sig.sig = sig;
        e.sig.parent = Some(p.id.clone());
        Some(e)
    }
}
