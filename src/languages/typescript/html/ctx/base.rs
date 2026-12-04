//! Id assignment, notes, relation labels and decoration for entries read from HTML pages.

use super::HtmlCtx;
use crate::base::html::Entry;
use crate::languages::typescript::html::ext::Ext;
use crate::languages::typescript::html::relation::Relation;
use crate::languages::typescript::html::ts_sig::TsSig;
use crate::model::{Symbol, Unresolved};

impl HtmlCtx {
    /// `id`, or `id~2`, `id~3`... when the id is already in use.
    pub(crate) fn unique(&mut self, id: String) -> String {
        if self.used.insert(id.clone()) {
            return id;
        }
        (2..)
            .map(|n| format!("{id}~{n}"))
            .find(|c| self.used.insert(c.clone()))
            .unwrap_or(id)
    }

    pub(crate) fn note(&mut self, symbol: &str, reason: &str) {
        self.unresolved.push(Unresolved {
            symbol: Some(symbol.to_string()),
            reason: reason.to_string(),
        });
    }

    /// An inherited/overridden label such as `Base.count` becomes `Base#count` when `Base` is in
    /// the dump.
    pub(crate) fn relation_label(&self, label: &str) -> String {
        match label.rsplit_once('.') {
            Some((owner, member)) if self.known.contains(owner) => format!("{owner}#{member}"),
            _ => label.to_string(),
        }
    }

    /// Copies the doc comment, location and relation notes of an entry onto its symbol.
    pub(crate) fn decorate(&self, s: &mut Symbol, e: &Entry<TsSig>) {
        s.docs = e.docs.clone();
        s.deprecated = e.sig.deprecated.clone();
        s.internal = e.sig.internal;
        for a in &e.sig.annotations {
            if !s.annotations.contains(a) {
                s.annotations.push(a.clone());
            }
        }
        s.location = e.sig.location.clone();
        for relation in [
            Relation::InheritedFrom,
            Relation::Overwrites,
            Relation::ImplementationOf,
        ] {
            if let Some(note) = e.sig.notes.iter().rev().find(|n| n.relation == relation) {
                Ext::Text(relation.key(), self.relation_label(&note.label)).apply(s);
            }
        }
    }
}
