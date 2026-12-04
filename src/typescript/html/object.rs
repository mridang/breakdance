//! Constructors for the object entries a page yields: its own entry, its members and its notes.

use super::doc_text::DocText;
use super::page_header::PageHeader;
use super::signature_entry::SignatureEntry;
use super::ts_sig::TsSig;
use crate::base::html::Entry;
use crate::model::{Location, Visibility};

/// Builds object entries with their TypeScript data stamped on.
pub(crate) struct Object;

impl Object {
    /// An object entry named by `name` rather than by the last segment of its path.
    pub(crate) fn named(
        kind: &'static str,
        name: &str,
        path: String,
        labels: Vec<String>,
        sig: TsSig,
    ) -> Entry<TsSig> {
        let mut entry = Entry::new(kind, path, labels, sig);
        entry.name = name.to_string();
        entry
    }

    /// An unresolved note: a page or member the reader could not turn into a symbol.
    pub(crate) fn note(path: &str, reason: &str) -> Entry<TsSig> {
        let mut entry = Self::named("unresolved", path, path.into(), vec![], TsSig::default());
        entry.sig.reason = Some(reason.to_string());
        entry
    }

    /// An entry for one signature read from a member section or a function page.
    pub(crate) fn signature(
        kind: &'static str,
        name: &str,
        path: String,
        read: SignatureEntry,
    ) -> Entry<TsSig> {
        let sig = TsSig {
            sig: read.sig,
            defaults: read.defaults,
            ..Default::default()
        };
        let mut entry = Self::named(kind, name, path, vec![], sig);
        Self::stamp_doc(&mut entry, &read.doc);
        entry.sig.stamp_where(read.location, read.relations);
        entry
    }

    /// The entry of a page itself: its id, owner, doc comment and location.
    pub(crate) fn page(
        kind: &'static str,
        p: &PageHeader,
        doc: &DocText,
        location: Option<Location>,
    ) -> Entry<TsSig> {
        let labels = p.labels.0.clone();
        let mut entry = Self::named(kind, &p.name, p.id.clone(), labels, TsSig::default());
        entry.sig.place(p.parent(), Visibility::Public, vec![]);
        Self::stamp_doc(&mut entry, doc);
        entry.sig.stamp_where(location, vec![]);
        entry
    }

    /// Stamps the doc comment: text, deprecation, `@internal` and annotation tags.
    fn stamp_doc(entry: &mut Entry<TsSig>, doc: &DocText) {
        entry.docs = doc.docs.clone();
        entry.sig.deprecated = doc.deprecated.clone();
        entry.sig.internal = doc.internal;
        entry.sig.annotations = doc.annotations.clone();
    }
}
