//! Builds the type reference of a union (`A | B`): its origin is the most specific origin of its
//! members.

use super::context::Ctx;
use crate::model::{Origin, TypeRef};

impl Ctx {
    /// Builds the reference for the union `text`, whose top-level members are `parts`, in the scope
    /// `scope`.
    pub(crate) fn union_type(
        &self,
        text: String,
        parts: &[String],
        scope: &str,
        tv: &[String],
    ) -> TypeRef {
        let subs: Vec<TypeRef> = parts.iter().map(|p| self.build(p, scope, tv)).collect();
        let nullable = subs.iter().any(|t| t.nullable == Some(true));
        let rest: Vec<&TypeRef> = subs
            .iter()
            .filter(|t| t.origin != Origin::Builtin)
            .collect();
        let origin = if rest.is_empty() {
            Origin::Builtin
        } else if rest.iter().any(|t| t.origin == Origin::Internal) {
            Origin::Internal
        } else if rest.iter().all(|t| t.origin == Origin::TypeParam) {
            Origin::TypeParam
        } else {
            Origin::Unknown
        };
        TypeRef {
            text,
            origin,
            target: None,
            args: vec![],
            nullable: Some(nullable),
        }
    }
}
