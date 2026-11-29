//! Marks the references to type parameters in scope, so each one is a `TypeParam` with no target.

use crate::model::*;
use serde_json::json;
use std::collections::BTreeMap;

/// Set `TypeParam` (no target) on every reference to a type parameter in scope.
pub(crate) fn mark_ref(t: &mut TypeRef, scope: &[String]) {
    let bare = t.text.trim_start_matches('?');
    if scope.iter().any(|n| n == bare) {
        t.origin = Origin::TypeParam;
        t.target = None;
    }
    for a in &mut t.args {
        mark_ref(a, scope);
    }
}

/// Apply [`mark_ref`] to every type of a symbol, including the docblock types kept in `ext`.
pub(crate) fn mark_symbol(s: &mut Symbol, scope: &[String]) {
    if let Some(t) = s.ty.as_mut() {
        mark_ref(t, scope);
    }
    for sup in &mut s.supertypes {
        mark_ref(&mut sup.ty, scope);
    }
    if let Some(sig) = s.signature.as_mut() {
        for p in &mut sig.params {
            if let Some(t) = p.ty.as_mut() {
                mark_ref(t, scope);
            }
        }
        if let Some(t) = sig.returns.as_mut() {
            mark_ref(t, scope);
        }
        for t in &mut sig.throws {
            mark_ref(t, scope);
        }
    }
    for key in ["doc_type", "return_doc_type"] {
        if let Some(v) = s.ext.get_mut(key)
            && let Ok(mut t) = serde_json::from_value::<TypeRef>(v.clone())
        {
            mark_ref(&mut t, scope);
            *v = json!(t);
        }
    }
    if let Some(v) = s.ext.get_mut("param_doc_types")
        && let Ok(mut m) = serde_json::from_value::<BTreeMap<String, TypeRef>>(v.clone())
    {
        for t in m.values_mut() {
            mark_ref(t, scope);
        }
        *v = json!(m);
    }
}
