//! The supertype of a conformance or inheritance relationship, resolved to an origin and a target.

use super::live::Live;
use super::origin::{classify, demangle};
use crate::model::{Origin, Supertype, Symbol, TypeRef};
use crate::swift::dump::Rel;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// Records a conformance or inheritance on its source symbol: the supertype, and any conditional
/// constraints the relationship carries under `conditional_conformances`.
pub(super) fn record(
    r: &Rel,
    sid: &str,
    live: &Live,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
    symbols: &mut BTreeMap<String, Symbol>,
) {
    let ty = supertype_type(r, live, ids, own);
    let relation = if r.kind == "conformsTo" {
        "conforms"
    } else {
        "extends"
    };
    let sym = symbols.get_mut(sid).expect("source id exists");
    if let Some(c) = &r.constraints {
        let list = sym
            .ext
            .entry("conditional_conformances".into())
            .or_insert(json!({}));
        list[ty.text.clone()] = c.clone();
    }
    sym.supertypes.push(Supertype {
        relation: relation.into(),
        ty,
    });
}

/// The type a conformance or inheritance points to. A target in the input is internal and
/// carries its id. Otherwise the name comes from the fallback, or from the USR, and the origin
/// is `Builtin` for the standard library and `External` for the rest.
pub(super) fn supertype_type(
    r: &Rel,
    live: &Live,
    ids: &BTreeMap<String, String>,
    own: &BTreeSet<String>,
) -> TypeRef {
    let mut ty = match ids.get(&r.target) {
        Some(tid) => {
            let t = &live.by_usr[&r.target].0;
            let mut tr = TypeRef::text(t.path.join("."));
            tr.origin = Origin::Internal;
            tr.target = Some(tid.clone());
            tr
        }
        None => {
            let text = r
                .fallback
                .clone()
                .or_else(|| demangle(&r.target))
                .unwrap_or_else(|| r.target.clone());
            let mut tr = TypeRef::text(text.clone());
            tr.origin = if text.starts_with("Swift.") {
                Origin::Builtin
            } else {
                classify(&r.target, own)
            };
            if tr.origin == Origin::Builtin || tr.origin == Origin::Unknown {
                tr.origin = if text.starts_with("Swift.") {
                    Origin::Builtin
                } else {
                    Origin::External
                };
            }
            tr
        }
    };
    ty.nullable = None;
    ty
}
