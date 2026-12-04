//! Marks the references to type parameters in scope, so each one is a `TypeParam` with no target.

use crate::model::*;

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

/// The type parameters in scope of a symbol: its own, then those of the class that declares it.
pub(crate) fn in_scope(own: &[TypeParam], class: &[String]) -> Vec<String> {
    own.iter()
        .map(|t| t.name.clone())
        .chain(class.iter().cloned())
        .collect()
}

/// Apply [`mark_ref`] to every typed field of a symbol. The docblock types kept in `ext` are marked
/// when they are built, because they are stored as JSON values.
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
}
