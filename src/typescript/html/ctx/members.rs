//! Builds members of class, interface and enum pages from HTML sections.

use super::*;

impl HtmlCtx {
    pub(crate) fn members(&mut self, p: &HtmlPage, scope: &[String]) {
        let root = p.doc.root_element();
        let instance = matches!(p.kind, PageKind::Class | PageKind::Interface);
        for section in all(root, "section.tsd-member") {
            self.member(p, section, instance, scope);
        }
        for li in all(root, "li.tsd-index-signature") {
            self.index_signature(p, li, scope);
        }
    }

    pub(crate) fn member(
        &mut self,
        p: &HtmlPage,
        section: ElementRef,
        instance: bool,
        scope: &[String],
    ) {
        let Some(h3) = one(section, "h3") else {
            return;
        };
        let name = first_child(h3, "span", None)
            .map(|e| Source::Text.read(e))
            .unwrap_or_default();
        if name.is_empty() {
            self.note(&p.id, "member without a name");
            return;
        }
        let tags = tag_texts(h3);
        let is_static = tags.iter().any(|t| t == "Static");
        let sep = if instance && !is_static { '#' } else { '.' };
        let base = format!("{}{sep}{name}", p.id);
        let visibility = visibility_of(section, &tags);
        let modifiers = tag_modifiers(&tags);
        let mut getset: Vec<Entry> = vec![];
        for (scope_el, sig_el) in signature_slots(section) {
            let entry = read_entry(scope_el, sig_el);
            let slot = Slot {
                name: name.clone(),
                base: base.clone(),
                parent: Some(p.id.clone()),
                visibility,
                modifiers: modifiers.clone(),
            };
            match entry.kind.as_deref() {
                Some(K_GET) | Some(K_SET) => getset.push(entry),
                Some(K_ENUM) => self.enum_member(p, &name, &entry),
                Some(K_CTOR) => self.callable(Kind::Constructor, slot, &entry, scope),
                Some(K_PROP) => self.property(slot, &entry, scope),
                _ if entry.sig.params.is_some() => self.callable(Kind::Method, slot, &entry, scope),
                _ => self.property(slot, &entry, scope),
            }
        }
        if !getset.is_empty() {
            let slot = Slot {
                name: name.clone(),
                base: base.clone(),
                parent: Some(p.id.clone()),
                visibility,
                modifiers,
            };
            self.accessor(slot, &getset, scope);
        }
    }

    pub(crate) fn enum_member(&mut self, p: &HtmlPage, name: &str, entry: &Entry) {
        let id = self.unique(format!("{}.{name}", p.id));
        let mut s = Symbol::new(id, Kind::EnumCase, name);
        s.visibility = Visibility::Public;
        s.parent = Some(p.id.clone());
        s.value = entry.sig.ty.clone();
        self.decorate(&mut s, entry);
        self.out.push(s);
    }
}
