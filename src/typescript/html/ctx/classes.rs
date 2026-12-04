//! Builds class, interface and enum symbols, including their supertypes.

use super::base::extra;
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
        let listed = extra::<Vec<serde_json::Value>>(e, "supertypes").unwrap_or_default();
        listed
            .iter()
            .map(|s| {
                let text = s["text"].as_str().unwrap_or_default().to_string();
                let target = s["targets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|t| t.as_str())
                    .find(|id| self.known.contains(*id))
                    .map(str::to_string);
                Supertype {
                    relation: s["relation"].as_str().unwrap_or_default().into(),
                    ty: TypeRef {
                        text,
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
