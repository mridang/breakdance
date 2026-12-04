//! Converts a method or constructor record: its parameters, result, throws and type parameters.

use super::context::Ctx;
use super::ext::Ext;
use super::generics::erase;
use super::modifiers::has_nullable;
use super::type_params::type_params;
use super::type_ref::parse_type;
use crate::languages::java::dump::{JMember, MemberKind};
use crate::model::{Kind, Param, ParamKind, Signature, Symbol};

/// Builds the symbol of a method or constructor, with its signature and its parameter annotations.
pub(crate) fn method_symbol(m: &JMember, parent: &str, cx: &Ctx, nul: bool) -> Symbol {
    let is_ctor = m.kind == MemberKind::Constructor;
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
    let ps = m
        .parameters
        .iter()
        .enumerate()
        .map(|(i, p)| {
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
    Ext::of_params(&m.parameters).apply(&mut s);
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
