//! Marks the references to type parameters in scope, so that a name bound by an owner is not read
//! as a type.

use crate::model::{Origin, Symbol, TypeRef};
use std::collections::BTreeMap;

/// Marks each reference to a type parameter in scope (the `T` of `Future<T>`) as
/// [`Origin::TypeParam`] with no target, recursing into the arguments.
fn mark_type_params(t: &mut TypeRef, scope: &[String]) {
    let base = t.text.trim_end_matches('?').trim_end();
    if t.args.is_empty() && scope.iter().any(|p| p == base) {
        t.origin = Origin::TypeParam;
        t.target = None;
    }
    for a in &mut t.args {
        mark_type_params(a, scope);
    }
}

/// Every type reference a symbol owns, mutably.
fn type_refs_mut(sym: &mut Symbol) -> Vec<&mut TypeRef> {
    let mut v: Vec<&mut TypeRef> = Vec::new();
    v.extend(sym.ty.as_mut());
    if let Some(sig) = sym.signature.as_mut() {
        for p in &mut sig.params {
            v.extend(p.ty.as_mut());
        }
        v.extend(sig.returns.as_mut());
        v.extend(sig.throws.iter_mut());
    }
    for s in &mut sym.supertypes {
        v.push(&mut s.ty);
    }
    for tp in &mut sym.type_params {
        v.extend(tp.bounds.iter_mut());
        v.extend(tp.default.as_mut());
    }
    v
}

/// A type parameter is in scope in its owner and in every member of that owner, so a method sees
/// both its own parameters and its class's. Runs after all symbols exist so that the owner's
/// parameters are known.
pub(super) fn mark_scoped_type_params(syms: &mut [Symbol]) {
    let declared: BTreeMap<String, Vec<String>> = syms
        .iter()
        .map(|s| {
            (
                s.id.clone(),
                s.type_params.iter().map(|p| p.name.clone()).collect(),
            )
        })
        .collect();
    for sym in syms.iter_mut() {
        let mut scope: Vec<String> = sym.type_params.iter().map(|p| p.name.clone()).collect();
        if let Some(outer) = sym.parent.as_ref().and_then(|p| declared.get(p)) {
            scope.extend(outer.iter().cloned());
        }
        if scope.is_empty() {
            continue;
        }
        for t in type_refs_mut(sym) {
            mark_type_params(t, &scope);
        }
    }
}
