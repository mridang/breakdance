//! Builds the symbols of namespace, function, variable and page-level HTML pages.

use super::*;

impl HtmlCtx {
    pub(crate) fn page(&mut self, p: &HtmlPage) {
        match p.kind {
            PageKind::Function => self.function_page(p),
            PageKind::Variable | PageKind::TypeAlias => self.value_page(p),
            PageKind::Class | PageKind::Interface => self.class_page(p),
            PageKind::Enum => self.enum_page(p),
            PageKind::Namespace | PageKind::Module => self.namespace_page(p),
        }
    }

    pub(crate) fn page_symbol(&self, p: &HtmlPage, kind: Kind) -> Symbol {
        let mut s = Symbol::new(p.id.clone(), kind, p.name.clone());
        s.visibility = Visibility::Public;
        s.parent = parent_of(p);
        let root = p.doc.root_element();
        apply_doc(&mut s, &read_doc(&page_comments(root), &p.labels));
        s.location = page_aside(root).and_then(location_of);
        s
    }

    pub(crate) fn namespace_page(&mut self, p: &HtmlPage) {
        let mut s = self.page_symbol(p, Kind::Other);
        let ts_kind = if p.kind == PageKind::Module {
            "module"
        } else {
            "namespace"
        };
        s.ext.insert("ts_kind".into(), json!(ts_kind));
        self.out.push(s);
    }

    pub(crate) fn function_page(&mut self, p: &HtmlPage) {
        let root = p.doc.root_element();
        for li in all(root, "div.col-content ul.tsd-signatures > li") {
            let Some(sig_el) = first_child(li, "div", Some("tsd-signature")) else {
                continue;
            };
            let entry = read_entry(li, sig_el);
            let slot = Slot {
                name: p.name.clone(),
                base: p.id.clone(),
                parent: parent_of(p),
                visibility: Visibility::Public,
                modifiers: vec![],
            };
            self.callable(Kind::Function, slot, &entry, &[]);
        }
    }

    pub(crate) fn value_page(&mut self, p: &HtmlPage) {
        let root = p.doc.root_element();
        let Some(sig_el) = all(root, "div.col-content > div.tsd-signature")
            .into_iter()
            .next()
        else {
            self.note(&p.id, "page has no declaration signature");
            return;
        };
        let parsed = parse_sig(&Source::Text.read(sig_el));
        let type_params = p.generics.as_deref().map(parse_tparams).unwrap_or_default();
        let scope: Vec<String> = type_params.iter().map(|t| t.name.clone()).collect();
        let kind = match p.kind {
            PageKind::Variable if p.is_const => Kind::Constant,
            PageKind::Variable => Kind::Variable,
            _ => Kind::TypeAlias,
        };
        let mut s = self.page_symbol(p, kind);
        s.type_params = type_params;
        s.ty = parsed.ty.as_deref().map(|t| type_ref(t, &scope));
        if kind != Kind::TypeAlias {
            s.value = parsed.value;
        }
        self.out.push(s);
    }
}
