//! Values kept in `ext`, and the native and docblock types that the symbol builders read.

use crate::model::*;
use crate::php::convert::ctx::*;
use crate::php::convert::marks::*;
use crate::php::convert::text::*;
use crate::php::input::Ty;
use serde_json::Value;

/// Keep the input values (visibility, docblock and nullable flags) in `ext`, keyed by the names the
/// input fields carry, because the model holds only converted forms of them.
pub(crate) fn raw_ext(
    s: &mut Symbol,
    vis: &str,
    doc: &Option<String>,
    ty: Option<&Ty>,
    ret: Option<&Ty>,
) {
    if !vis.is_empty() {
        s.ext.insert("visibility".into(), Value::String(vis.into()));
    }
    if let Some(d) = doc {
        s.ext.insert("docComment".into(), Value::String(d.clone()));
    }
    if ty.is_some_and(|t| t.nullable) {
        s.ext.insert("type_nullable".into(), Value::Bool(true));
    }
    if ret.is_some_and(|t| t.nullable) {
        s.ext
            .insert("returnType_nullable".into(), Value::Bool(true));
    }
}

/// The native type of a type node of the input as a [`TypeRef`].
pub(crate) fn native_ty(ctx: &Ctx, t: &Ty, ns: &str) -> TypeRef {
    ctx.type_ref(&t.text, true, ns, Some(t.nullable))
}

/// The `ext` value of a docblock type, marked against the type parameters in `scope`, or `None`
/// when the tag body has no type.
pub(crate) fn doc_type_ext(ctx: &Ctx, tag_body: &str, ns: &str, scope: &[String]) -> Option<Value> {
    let (ty, _) = take_type(tag_body);
    if ty.is_empty() || ty.starts_with('$') {
        return None;
    }
    let mut t = ctx.type_ref(&ty, false, ns, None);
    mark_ref(&mut t, scope);
    serde_json::to_value(t).ok()
}
