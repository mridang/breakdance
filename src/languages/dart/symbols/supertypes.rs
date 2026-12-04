//! The supertypes of a declaration, and the modifiers its labels name.

use super::builder::Builder;
use crate::languages::dart::package::Supertypes;
use crate::model::Supertype;

impl Builder {
    /// The supertypes of a declaration, by the relation each plays.
    pub(super) fn supertypes(&self, s: &Supertypes) -> Vec<Supertype> {
        let mut v = vec![];
        if let Some(e) = &s.extends {
            v.push(Supertype {
                relation: "extends".into(),
                ty: self.ctx.type_ref(e, None),
            });
        }
        for (list, relation) in [
            (&s.implements, "implements"),
            (&s.mixins, "with"),
            (&s.on, "on"),
        ] {
            for t in list {
                v.push(Supertype {
                    relation: relation.into(),
                    ty: self.ctx.type_ref(t, None),
                });
            }
        }
        v
    }
}

/// The modifiers a declaration's labels name, in the order the model lists them.
pub(super) fn modifiers(labels: &[String]) -> Vec<String> {
    [
        ("abstract", "abstract"),
        ("sealed", "sealed"),
        ("base", "base"),
        ("final", "final"),
        ("interface", "interface"),
        ("mixinClass", "mixin"),
    ]
    .into_iter()
    .filter(|(label, _)| labels.iter().any(|l| l == label))
    .map(|(_, m)| m.to_string())
    .collect()
}
