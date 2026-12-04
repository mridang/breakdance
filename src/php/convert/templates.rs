//! Template parameters: the `@template` tags of a class or method, and the type parameters in scope
//! of each symbol.

use crate::model::*;
use crate::php::convert::ctx::*;
use crate::php::convert::doc::*;
use crate::php::convert::marks::*;
use std::collections::BTreeMap;

/// `@template` / `@template-covariant` tags of a class or method docblock.
pub(crate) fn template_params(ctx: &Ctx, doc: Option<&Doc>, ns: &str) -> Vec<TypeParam> {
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

/// Type parameters in scope for each symbol: its own, then its parent class's.
pub(crate) fn mark_type_params(symbols: &mut [Symbol]) {
    let class_tps: BTreeMap<String, Vec<String>> = symbols
        .iter()
        .filter(|s| !s.type_params.is_empty())
        .map(|s| {
            (
                s.id.clone(),
                s.type_params.iter().map(|t| t.name.clone()).collect(),
            )
        })
        .collect();
    for s in symbols.iter_mut() {
        let mut scope: Vec<String> = s.type_params.iter().map(|t| t.name.clone()).collect();
        if let Some(p) = &s.parent
            && let Some(names) = class_tps.get(p)
        {
            scope.extend(names.iter().cloned());
        }
        if !scope.is_empty() {
            mark_symbol(s, &scope);
        }
    }
}
