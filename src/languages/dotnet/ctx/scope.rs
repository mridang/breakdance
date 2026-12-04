//! Type parameter scopes and conversion of a raw type object to a type reference.

use crate::languages::dotnet::clr::names::clr_text;
use crate::languages::dotnet::ctx::ctx::Ctx;
use crate::languages::dotnet::raw::attrs::TpId;
use crate::languages::dotnet::raw::types::TypeObj;
use crate::languages::dotnet::text::csharp::csharp;
use crate::model::*;

/// Type parameters in scope: the enclosing types' (outermost first), then the declaration's
/// own (`mps`, for generic methods).
#[derive(Clone, Default)]
pub(crate) struct Scope {
    pub(crate) tps: Vec<String>,
    pub(crate) mps: Vec<String>,
}

impl Scope {
    pub(crate) fn names(&self) -> Vec<String> {
        self.tps.iter().chain(&self.mps).cloned().collect()
    }
}

pub(crate) fn names_of(tps: &[TpId]) -> Vec<String> {
    tps.iter().map(|t| t.id.clone()).collect()
}

pub(crate) fn type_ref(c: &Ctx, obj: &TypeObj, scope: &Scope, context: Option<u8>) -> TypeRef {
    let annotated = csharp(&obj.full_name).trim_end().ends_with('?');
    let uid = obj
        .uid
        .strip_prefix("System.Nullable{")
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(&obj.uid);
    let mut text = clr_text(uid, &scope.tps, &scope.mps);
    if annotated {
        text.push('?');
    }
    let mut t = c.parse(&text, &scope.names());
    t.nullable = if annotated {
        Some(true)
    } else if c.is_value_type(&t) || t.origin == Origin::TypeParam {
        None
    } else if context == Some(1) {
        Some(false)
    } else {
        None
    };
    t
}
