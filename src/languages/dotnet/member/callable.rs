//! Reads the signature of a callable member from its raw node.

use crate::languages::dotnet::clr::names::clr_text;
use crate::languages::dotnet::clr::params::{CParam, c_param};
use crate::languages::dotnet::ctx::ctx::Ctx;
use crate::languages::dotnet::ctx::scope::{Scope, type_ref};
use crate::languages::dotnet::member::naming::param_id;
use crate::languages::dotnet::raw::node::Node;
use crate::languages::dotnet::raw::types::RawParam;
use crate::languages::dotnet::text::brackets::skip_attrs;
use crate::languages::dotnet::text::csharp::content_csharp;
use crate::languages::dotnet::text::leading::{leading, param_list};
use crate::languages::dotnet::text::split::split_args;
use crate::model::*;

/// Parameters of a callable, with by-ref keywords and defaults taken from the C# text.
pub(crate) struct Callable {
    pub(crate) params: Vec<Param>,
    pub(crate) ids: Vec<String>,
    pub(crate) in_params: Vec<String>,
    pub(crate) param_ext: Vec<ParamExt>,
    pub(crate) matched: bool,
}

/// The extension facts of one parameter: its name, modifier, receiver flag and nullability.
pub(crate) struct ParamExt {
    pub(crate) name: String,
    pub(crate) modifier: Option<String>,
    pub(crate) this: bool,
    pub(crate) nullable: Option<bool>,
}

pub(crate) fn callable(c: &Ctx, node: &Node, scope: &Scope, context: Option<u8>) -> Callable {
    let raw: Vec<RawParam> = node
        .syntax
        .as_ref()
        .map(|s| s.parameters.clone())
        .unwrap_or_default();
    let (_, _, rest) = leading(skip_attrs(content_csharp(&node.syntax)));
    let cps: Vec<CParam> = param_list(rest)
        .map(|inner| split_args(inner).iter().map(|i| c_param(i)).collect())
        .unwrap_or_default();
    let matched = cps.len() == raw.len();
    let mut out = Callable {
        params: vec![],
        ids: vec![],
        in_params: vec![],
        param_ext: vec![],
        matched,
    };
    for (i, p) in raw.iter().enumerate() {
        let cp = if matched {
            cps[i].clone()
        } else {
            CParam::default()
        };
        let ty = p.ty.as_ref().map(|t| type_ref(c, t, scope, context));
        let ty_clr =
            p.ty.as_ref()
                .map(|t| clr_text(&t.uid, &scope.tps, &scope.mps))
                .unwrap_or_default();
        out.ids.push(param_id(&cp.modifier, &ty_clr));
        if cp.modifier.as_deref() == Some("in") {
            out.in_params.push(p.id.clone());
        }
        let kind = match cp.modifier.as_deref() {
            Some("ref" | "in") => ParamKind::ByRef,
            Some("out") => ParamKind::Out,
            Some("params") => ParamKind::Variadic,
            _ => ParamKind::Positional,
        };
        out.param_ext.push(ParamExt {
            name: p.id.clone(),
            modifier: cp.modifier.clone(),
            this: cp.this,
            nullable: ty.as_ref().and_then(|t| t.nullable),
        });
        out.params.push(Param {
            name: p.id.clone(),
            kind,
            ty,
            optional: cp.default.is_some(),
            default: cp.default,
        });
    }
    out
}
