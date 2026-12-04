//! Builds the type reference of a type text: its origin, target, arguments and nullability.

use super::context::Ctx;
use crate::model::TypeRef;
use crate::ruby::text::{matching, norm, split_top};

impl Ctx {
    /// Builds a `TypeRef` from RBS type text, in the scope of the owning type `scope`.
    pub(crate) fn ty(&self, s: &str, scope: &str) -> TypeRef {
        self.ty_in(s, scope, &[])
    }

    /// Like [`Ctx::ty`], with the method's own type parameters (`extra`) also in scope.
    pub(crate) fn ty_in(&self, s: &str, scope: &str, extra: &[String]) -> TypeRef {
        let mut tv = self.class_tvars(scope);
        tv.extend(extra.iter().cloned());
        self.build(s, scope, &tv)
    }

    /// Builds the reference for `s`; a union is handed to [`Ctx::union_type`], a `(...)` group is
    /// unwrapped.
    pub(crate) fn build(&self, s: &str, scope: &str, tv: &[String]) -> TypeRef {
        let text = norm(s);
        let parts = split_top(&text, '|');
        if parts.len() > 1 {
            return self.union_type(text, &parts, scope, tv);
        }
        let mut core = text.as_str();
        let mut nullable = None;
        if core.len() > 1 && core.ends_with('?') && !core.starts_with('^') {
            core = &core[..core.len() - 1];
            nullable = Some(true);
        }
        if core.starts_with('(') && matching(core, 0) == Some(core.len() - 1) {
            let mut inner = self.build(&core[1..core.len() - 1], scope, tv);
            inner.text = text.clone();
            if nullable.is_some() {
                inner.nullable = nullable;
            }
            return inner;
        }
        let mut args = vec![];
        let mut base = core;
        if let Some(i) = core.find('[')
            && i > 0
            && core.ends_with(']')
            && !core.starts_with('{')
            && !core.starts_with('^')
        {
            base = &core[..i];
            args = split_top(&core[i + 1..core.len() - 1], ',')
                .iter()
                .map(|a| self.build(a, scope, tv))
                .collect();
        }
        let (origin, target) = self.base_origin(base, scope, tv);
        if base == "nil" {
            nullable = Some(true);
        } else if nullable.is_none()
            && (base == "bool"
                || (base != "Boolean"
                    && base
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_uppercase() || c == ':')))
        {
            nullable = Some(false);
        }
        TypeRef {
            text,
            origin,
            target,
            args,
            nullable,
        }
    }
}
