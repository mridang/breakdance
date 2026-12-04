//! Template parameters: the `@template` tags of a class or method docblock.

use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::doc::Doc;
use crate::model::*;

impl TypeParam {
    /// The `@template` and `@template-covariant` tags of a docblock, in order, as type parameters.
    /// A tag `@template T of Bound` gives the bound; a covariant tag gives the variance.
    pub(crate) fn from_doc(ctx: &Ctx, doc: Option<&Doc>, ns: &str) -> Vec<TypeParam> {
        let Some(doc) = doc else {
            return vec![];
        };
        let mut out = vec![];
        for t in doc
            .tags
            .iter()
            .filter(|t| t.name == "template" || t.name == "template-covariant")
        {
            let mut it = t.body.split_whitespace();
            if let Some(n) = it.next() {
                let bounds = if it.next() == Some("of") {
                    it.next()
                        .map(|b| vec![ctx.type_ref(b, false, ns, None)])
                        .unwrap_or_default()
                } else {
                    vec![]
                };
                out.push(TypeParam {
                    name: n.into(),
                    bounds,
                    variance: (t.name != "template").then(|| "covariant".into()),
                    default: None,
                });
            }
        }
        out
    }
}
