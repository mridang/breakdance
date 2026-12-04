//! Id assignment, notes, relation labels and decoration for entries read from HTML pages.

use super::*;

/// Where an entry goes: its name, id base, owner, visibility and modifiers.
pub(crate) fn slot(e: &Entry<TsSig>) -> Slot {
    Slot {
        name: e.name.clone(),
        base: e.path.clone(),
        parent: e.sig.parent.clone(),
        visibility: e.sig.visibility.unwrap_or(Visibility::Public),
        modifiers: e.sig.modifiers.clone(),
    }
}

impl HtmlCtx {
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
        for key in ["inherited_from", "overwrites", "implementation_of"] {
            if let Some((_, label)) = e.sig.notes.iter().rev().find(|(k, _)| *k == key) {
                s.ext.insert(key.into(), json!(self.relation_label(label)));
            }
        }
    }
}
