//! The callable builder: one method or namespace-level function of the input, with its signature,
//! modifiers, docblock and the input fields kept in `ext`.

use crate::model::*;
use crate::php::convert::base::*;
use crate::php::convert::callable_docs::*;
use crate::php::convert::callable_params::*;
use crate::php::convert::ctx::*;
use crate::php::convert::ext::*;
use crate::php::convert::marks::*;
use crate::php::convert::templates::*;
use crate::php::convert::visibility::*;
use crate::php::input::{Class, ClassKind, Method};
use serde_json::Value;

/// One callable of the input: a method of `owner`, or a namespace-level function when `owner` is
/// `None`. `class_scope` holds the type parameters of the declaring class.
pub(crate) fn callable(
    ctx: &Ctx,
    owner: Option<&Class>,
    m: &Method,
    ns: &str,
    class_scope: &[String],
) -> Symbol {
    let kind = match owner {
        None => Kind::Function,
        Some(_) if m.name.eq_ignore_ascii_case("__construct") => Kind::Constructor,
        Some(_) => Kind::Method,
    };
    let owner_name = owner.map(|c| c.name.as_str());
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
    );
    s.visibility = vis(&m.visibility);
    s.type_params = template_params(ctx, d.doc.as_ref(), ns);
    let scope = in_scope(&s.type_params, class_scope);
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
            s.ext.insert(key.into(), Value::Bool(true));
        }
    }
    if m.is_static {
        s.modifiers.push("static".into());
    }
    let in_interface = owner.is_some_and(|c| c.kind == ClassKind::Interface);
    if m.is_abstract && !in_interface {
        s.modifiers.push("abstract".into());
    }
    if m.is_final {
        s.modifiers.push("final".into());
    }
    let (params, raw_params) = native_params(ctx, m, ns);
    let (param_docs, throws) = doc_tags(ctx, &mut s, &d, ns, &scope);
    if !raw_params.is_empty() {
        s.ext.insert("parameters".into(), Value::Array(raw_params));
    }
    if !param_docs.is_empty() {
        s.ext.insert(
            "param_doc_types".into(),
            Value::Object(param_docs.into_iter().collect()),
        );
    }
    s.signature = Some(Signature {
        params,
        returns: m.return_type.as_ref().map(|t| native_ty(ctx, t, ns)),
        throws,
    });
    if let Some(l) = m.line {
        s.ext.insert("line".into(), Value::from(l));
    }
    s
}
