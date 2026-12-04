//! Id assignment, notes, relation labels and decoration for entries read from HTML pages.

use super::*;

/// The value stored under `key` in an entry's `extra`, read back as `T`.
pub(crate) fn extra<T: serde::de::DeserializeOwned>(e: &Entry<TsSig>, key: &str) -> Option<T> {
    serde_json::from_value(e.extra.get(key)?.clone()).ok()
}

/// Where an entry goes: its name, id base, owner, visibility and modifiers.
pub(crate) fn slot(e: &Entry<TsSig>) -> Slot {
    Slot {
        name: e.name.clone(),
        base: e.path.clone(),
        parent: extra(e, "parent"),
        visibility: extra(e, "visibility").unwrap_or(Visibility::Public),
        modifiers: extra(e, "modifiers").unwrap_or_default(),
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
        s.deprecated = extra(e, "deprecated");
        s.internal = extra(e, "internal").unwrap_or(false);
        for a in extra::<Vec<String>>(e, "annotations").unwrap_or_default() {
            if !s.annotations.contains(&a) {
                s.annotations.push(a);
            }
        }
        s.location = extra(e, "location");
        for key in ["inherited_from", "overwrites", "implementation_of"] {
            if let Some(label) = extra::<String>(e, key) {
                s.ext.insert(key.into(), json!(self.relation_label(&label)));
            }
        }
    }
}
