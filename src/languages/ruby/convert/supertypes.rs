//! Adds a supertype once per relation and target, keeping the first spelling seen.

use crate::languages::ruby::text::strip_abs;
use crate::model::{Supertype, TypeRef};

/// Adds a supertype unless one with the same relation and target is already present.
pub(crate) fn push_unique(v: &mut Vec<Supertype>, relation: &str, ty: TypeRef) {
    let key = ty
        .target
        .clone()
        .unwrap_or_else(|| strip_abs(&ty.text).to_string());
    if !v.iter().any(|s| {
        s.relation == relation
            && s.ty
                .target
                .clone()
                .unwrap_or_else(|| strip_abs(&s.ty.text).to_string())
                == key
    }) {
        v.push(Supertype {
            relation: relation.into(),
            ty,
        });
    }
}
