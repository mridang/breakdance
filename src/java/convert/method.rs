//! Converts a method or constructor record: its parameters, result, throws and type parameters.

use super::context::Ctx;
use super::generics::erase;
use super::modifiers::has_nullable;
use super::type_params::type_params;
use super::type_ref::parse_type;
use crate::java::dump::JMember;
use crate::model::{Kind, Param, ParamKind, Signature, Symbol};
use serde_json::{Value, json};

/// Builds the symbol of a method or constructor, with its signature and its parameter annotations.
pub(crate) fn method_symbol(m: &JMember, parent: &str, cx: &Ctx, nul: bool) -> Symbol {
    let is_ctor = m.kind == "CONSTRUCTOR";
    let params: Vec<String> = m.parameters.iter().map(|p| erase(&p.ty)).collect();
    let id = format!("{parent}#{}({})", m.name, params.join(","));
    let kind = if is_ctor {
        Kind::Constructor
    } else {
        Kind::Method
    };
    let name = if is_ctor {
        parent.rsplit('.').next().unwrap_or(parent).to_string()
    } else {
        m.name.clone()
    };
    let mut s = Symbol::new(id, kind, name);
    let n = m.parameters.len();
    let mut pann = serde_json::Map::new();
    let ps = m
        .parameters
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if !p.annotations.is_empty() {
                pann.insert(p.name.clone(), json!(p.annotations));
            }
            let variadic = m.var_args && i + 1 == n;
            Param {
                name: p.name.clone(),
                kind: if variadic {
                    ParamKind::Variadic
                } else {
                    ParamKind::Positional
                },
                ty: Some(parse_type(&p.ty, cx, has_nullable(&p.annotations))),
                optional: variadic,
                default: None,
            }
        })
        .collect();
    if !pann.is_empty() {
        s.ext
            .insert("param_annotations".into(), Value::Object(pann));
    }
    s.signature = Some(Signature {
        params: ps,
        returns: if is_ctor {
            None
        } else {
            m.return_type.as_deref().map(|r| parse_type(r, cx, nul))
        },
        throws: m.throws.iter().map(|t| parse_type(t, cx, false)).collect(),
    });
    s.type_params = type_params(&m.type_parameters, cx);
    s.value = m.default_value.clone();
    s
}
