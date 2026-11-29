//! The callable builder: one method or namespace-level function of the dump, with its signature,
//! modifiers, docblock and raw input fields.

use super::attrs::*;
use super::base::*;
use super::callable_docs::*;
use super::callable_params::*;
use super::callables::*;
use super::ctx::*;
use super::ext::*;
use super::input::*;
use super::templates::*;
use crate::model::*;
use serde_json::{Value, json};

/// One callable of the dump: a method of `owner`, or a namespace-level function when `owner` is
/// `None`. Both carry the same fields, so one builder reads both.
pub(crate) fn callable(ctx: &Ctx, owner: Option<&Class>, m: &Method, ns: &str) -> Symbol {
    let kind = match owner {
        None => Kind::Function,
        Some(_) if m.name.eq_ignore_ascii_case("__construct") => Kind::Constructor,
        Some(_) => Kind::Method,
    };
    let owner_name = owner.map(|c| c.name.as_str());
    let owner_kind = owner.map_or("", |c| c.kind.as_str());
    let (mut s, d) = base_symbol(
        match owner_name {
            Some(name) => format!("{name}::{}()", m.name),
            None => m.name.clone(),
        },
        kind,
        m.name.rsplit('\\').next().unwrap_or(&m.name),
        owner_name,
        &m.doc_comment,
        m.deprecated,
        &m.attributes,
    );
    s.visibility = vis(&m.visibility);
    s.type_params = template_params(ctx, d.doc.as_ref(), ns);
    raw_ext(
        &mut s,
        &m.visibility,
        &m.doc_comment,
        None,
        m.return_type.as_ref(),
    );
    for (key, v) in [
        ("static", m.is_static),
        ("abstract", m.is_abstract),
        ("final", m.is_final),
        ("deprecated", m.deprecated),
    ] {
        if v {
            s.ext.insert(key.into(), json!(true));
        }
    }
    if m.is_static {
        s.modifiers.push("static".into());
    }
    if m.is_abstract && owner_kind != "interface" {
        s.modifiers.push("abstract".into());
    }
    if m.is_final {
        s.modifiers.push("final".into());
    }
    let (params, raw_params) = native_params(ctx, m, ns);
    let (param_docs, throws) = doc_tags(ctx, &mut s, &d, ns);
    if !raw_params.is_empty() {
        s.ext.insert("parameters".into(), Value::Array(raw_params));
    }
    if !param_docs.is_empty() {
        s.ext.insert("param_doc_types".into(), json!(param_docs));
    }
    s.signature = Some(Signature {
        params,
        returns: m.return_type.as_ref().map(|t| native_ty(ctx, t, ns)),
        throws,
    });
    if m.return_by_ref {
        s.ext.insert("returns_by_ref".into(), json!(true));
    }
    if m.synthetic {
        s.ext.insert("synthetic".into(), json!(true));
    }
    if let Some(l) = m.line {
        s.ext.insert("line".into(), json!(l));
    }
    s
}
