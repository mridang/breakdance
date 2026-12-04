//! Builds class, interface and enum symbols, including their supertypes.

use super::*;

impl HtmlCtx {
    pub(crate) fn class_page(&mut self, e: &Entry<TsSig>) {
        let kind = match e.kind {
            "interface" => Kind::Interface,
            "enum" => Kind::Enum,
            _ => Kind::Class,
        };
        let type_params = e
            .sig
            .sig
            .tparams
            .as_deref()
            .map(parse_tparams)
            .unwrap_or_default();
        let scope: Vec<String> = type_params.iter().map(|t| t.name.clone()).collect();
        let mut s = self.page_symbol(e, kind);
        s.type_params = type_params;
        s.supertypes = self.supertypes(e);
        self.out.push(s);
        for member in &e.members {
            self.build(member, &scope);
        }
    }

    /// The supertypes the entry lists; a link counts as internal when it names a known page.
    pub(crate) fn supertypes(&self, e: &Entry<TsSig>) -> Vec<Supertype> {
        e.sig
            .supertypes
            .iter()
            .map(|s| {
                let target = s
                    .targets
                    .iter()
                    .find(|id| self.known.contains(*id))
                    .cloned();
                Supertype {
                    relation: s.relation.clone(),
                    ty: TypeRef {
                        text: s.text.clone(),
                        origin: if target.is_some() {
                            Origin::Internal
                        } else {
                            Origin::Unknown
                        },
                        target,
                        args: vec![],
                        nullable: None,
                    },
                }
            })
            .collect()
    }
}
