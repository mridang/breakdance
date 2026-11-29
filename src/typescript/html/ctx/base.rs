//! Id assignment, notes, relation labels, decoration and type links for HTML pages.

use super::*;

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

    pub(crate) fn decorate(&self, s: &mut Symbol, e: &Entry) {
        apply_doc(s, &e.doc);
        s.location = e.location.clone();
        for (key, label) in &e.relations {
            s.ext
                .insert((*key).into(), json!(self.relation_label(label)));
        }
    }

    pub(crate) fn link_type(&self, li: ElementRef, text: String) -> TypeRef {
        let target = all(li, "a")
            .iter()
            .filter_map(|a| a.value().attr("href"))
            .filter_map(|h| {
                h.rsplit('/')
                    .next()?
                    .strip_suffix(".html")
                    .map(str::to_string)
            })
            .find(|id| self.known.contains(id));
        TypeRef {
            text,
            origin: if target.is_some() {
                Origin::Internal
            } else {
                Origin::Unknown
            },
            target,
            args: vec![],
            nullable: None,
        }
    }
}
