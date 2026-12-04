//! The type parameters in scope of a symbol, and the marking of each reference to one as a
//! `TypeParam` with no target.

use crate::model::*;
use std::collections::BTreeMap;

/// The names of the type parameters in scope at one symbol.
#[derive(Default)]
pub(crate) struct Scope(Vec<String>);

impl Scope {
    /// The scope of a declaration with the given type parameters.
    pub(crate) fn of(own: &[TypeParam]) -> Scope {
        Scope(own.iter().map(|t| t.name.clone()).collect())
    }

    /// This scope followed by the outer scope (a class's, for a member of it).
    pub(crate) fn with(mut self, outer: &Scope) -> Scope {
        self.0.extend(outer.0.iter().cloned());
        self
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn contains(&self, name: &str) -> bool {
        self.0.iter().any(|n| n == name)
    }

    /// Sets `TypeParam` (no target) on every reference to a type parameter in scope.
    pub(crate) fn mark(&self, t: &mut TypeRef) {
        let bare = t.text.trim_start_matches('?');
        if self.contains(bare) {
            t.origin = Origin::TypeParam;
            t.target = None;
        }
        for a in &mut t.args {
            self.mark(a);
        }
    }

    /// Applies [`Scope::mark`] to every typed field of a symbol.
    fn mark_symbol(&self, s: &mut Symbol) {
        if let Some(t) = s.ty.as_mut() {
            self.mark(t);
        }
        for sup in &mut s.supertypes {
            self.mark(&mut sup.ty);
        }
        if let Some(sig) = s.signature.as_mut() {
            for p in &mut sig.params {
                if let Some(t) = p.ty.as_mut() {
                    self.mark(t);
                }
            }
            if let Some(t) = sig.returns.as_mut() {
                self.mark(t);
            }
            for t in &mut sig.throws {
                self.mark(t);
            }
        }
    }

    /// Marks every symbol with the type parameters in scope of it: its own, then those of the
    /// class that declares it. A class's own type parameters are scoped over its members.
    pub(crate) fn mark_all(symbols: &mut [Symbol]) {
        let class_scopes: BTreeMap<String, Scope> = symbols
            .iter()
            .filter(|s| !s.type_params.is_empty())
            .map(|s| (s.id.clone(), Scope::of(&s.type_params)))
            .collect();
        for s in symbols.iter_mut() {
            let mut scope = Scope::of(&s.type_params);
            if let Some(p) = &s.parent
                && let Some(outer) = class_scopes.get(p)
            {
                scope = scope.with(outer);
            }
            if !scope.is_empty() {
                scope.mark_symbol(s);
            }
        }
    }
}
