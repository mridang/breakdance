//! Builds class and enum pages from HTML, including their supertypes.

use super::*;

impl HtmlCtx {
    pub(crate) fn class_page(&mut self, p: &HtmlPage) {
        let kind = if p.kind == PageKind::Interface {
            Kind::Interface
        } else {
            Kind::Class
        };
        let type_params = p.generics.as_deref().map(parse_tparams).unwrap_or_default();
        let scope: Vec<String> = type_params.iter().map(|t| t.name.clone()).collect();
        let mut s = self.page_symbol(p, kind);
        if p.is_abstract {
            s.modifiers.push("abstract".into());
        }
        s.type_params = type_params;
        s.supertypes = self.supertypes(p);
        self.out.push(s);
        self.members(p, &scope);
        if p.kind == PageKind::Interface {
            self.call_signatures(p, &scope);
        }
    }

    pub(crate) fn enum_page(&mut self, p: &HtmlPage) {
        let s = self.page_symbol(p, Kind::Enum);
        self.out.push(s);
        self.members(p, &[]);
    }

    pub(crate) fn supertypes(&self, p: &HtmlPage) -> Vec<Supertype> {
        let root = p.doc.root_element();
        let mut found: Vec<(&str, TypeRef)> = vec![];
        for target in all(root, "section.tsd-hierarchy span.tsd-hierarchy-target") {
            if Source::Text.read(target) != p.name {
                continue;
            }
            let base_item = target
                .parent()
                .and_then(|n| n.parent())
                .and_then(|n| n.parent())
                .and_then(ElementRef::wrap)
                .filter(|li| has_class(li, "tsd-hierarchy-item"));
            if let Some(li) = base_item {
                found.push(("extends", self.link_type(li, own_text(li, &["ul"]))));
            }
        }
        for panel in all(root, "section.tsd-panel") {
            let relation = match one(panel, "h4").map(|e| Source::Text.read(e)).as_deref() {
                Some("Extends") => "extends",
                Some("Implements") => "implements",
                _ => continue,
            };
            for li in all(panel, "ul.tsd-hierarchy > li") {
                found.push((relation, self.link_type(li, own_text(li, &["ul"]))));
            }
        }
        let mut out: Vec<Supertype> = vec![];
        for (relation, ty) in found {
            if !out
                .iter()
                .any(|s| s.relation == relation && s.ty.text == ty.text)
            {
                out.push(Supertype {
                    relation: relation.into(),
                    ty,
                });
            }
        }
        out
    }
}
