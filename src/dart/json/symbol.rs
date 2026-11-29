//! The fields every symbol shares, and the type parameters of a declaration.

use super::annotations::{ann_name, deprecation, strip_docs};
use super::ctx::Ctx;
use super::helpers::{Obj, objs, s, strs};
use super::type_ref::type_ref;
use crate::model::*;

/// Fill the fields every declaration shares. An input field with no shared slot keeps its original
/// value under its own name in `ext`.
pub(super) fn base(
    id: String,
    kind: Kind,
    name: &str,
    o: &Obj,
    parent: Option<&str>,
    ctx: &Ctx,
) -> Symbol {
    let _ = ctx;
    let mut sym = Symbol::new(id, kind, name);
    sym.parent = parent.map(String::from);
    sym.annotations = strs(o, "annotations");
    sym.docs = s(o, "doc").and_then(strip_docs);
    sym.deprecated = deprecation(o, &sym.annotations);
    for key in [
        "doc",
        "kind",
        "nullable",
        "synthetic",
        "initializer",
        "default",
    ] {
        if let Some(v) = o.get(key) {
            sym.ext.insert(key.to_string(), v.clone());
        }
    }
    let names: Vec<&str> = sym.annotations.iter().map(|a| ann_name(a)).collect();
    sym.internal = names
        .iter()
        .any(|n| matches!(*n, "internal" | "visibleForTesting"));
    sym.visibility = if name.split('.').any(|p| p.starts_with('_')) {
        Visibility::Private
    } else if names.contains(&"protected") {
        Visibility::Protected
    } else {
        Visibility::Public
    };
    sym
}

pub(super) fn type_params(o: &Obj, ctx: &Ctx) -> Vec<TypeParam> {
    objs(o, "typeParameters")
        .into_iter()
        .map(|p| TypeParam {
            name: s(p, "name").unwrap_or("").to_string(),
            bounds: s(p, "bound")
                .map(|x| vec![type_ref(x, None, ctx)])
                .unwrap_or_default(),
            variance: None,
            default: None,
        })
        .collect()
}
