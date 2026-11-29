//! Raw input values kept in `ext`, and the native and docblock types that the symbol builders read.

use crate::model::*;
use crate::php::json::ctx::*;
use crate::php::json::members::*;
use crate::php::json::text::*;
use serde_json::{Value, json};

/// Keep the original input values (visibility, docblock, flags, type kinds) in `ext`, keyed by
/// the input field name, because the model holds only converted forms of them.
pub(crate) fn raw_ext(
    s: &mut Symbol,
    vis: &str,
    doc: &Option<String>,
    ty: Option<&Ty>,
    ret: Option<&Ty>,
) {
    if !vis.is_empty() {
        s.ext.insert("visibility".into(), json!(vis));
    }
    if let Some(d) = doc {
        s.ext.insert("docComment".into(), json!(d));
    }
    if let Some(k) = ty.and_then(|t| t.kind.as_ref()) {
        s.ext.insert("type_kind".into(), json!(k));
    }
    if let Some(k) = ret.and_then(|t| t.kind.as_ref()) {
        s.ext.insert("returnType_kind".into(), json!(k));
    }
    if ty.is_some_and(|t| t.nullable) {
        s.ext.insert("type_nullable".into(), json!(true));
    }
    if ret.is_some_and(|t| t.nullable) {
        s.ext.insert("returnType_nullable".into(), json!(true));
    }
}

/// The native type of a type node of the dump as a [`TypeRef`].
pub(crate) fn native_ty(ctx: &Ctx, t: &Ty, ns: &str) -> TypeRef {
    ctx.type_ref(&t.text, true, ns, Some(t.nullable))
}

/// The `ext` value of a docblock type, or `None` when the tag body has no type.
pub(crate) fn doc_type_ext(ctx: &Ctx, tag_body: &str, ns: &str) -> Option<Value> {
    let (ty, _) = take_type(tag_body);
    if ty.is_empty() || ty.starts_with('$') {
        return None;
    }
    serde_json::to_value(ctx.type_ref(&ty, false, ns, None)).ok()
}
