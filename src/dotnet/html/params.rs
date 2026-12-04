//! Reads parameter rows and member nodes from HTML member sections.

use crate::dotnet::html::attrs::leading_attrs;
use crate::dotnet::html::items::{item_parts, return_text, uid_params};
use crate::dotnet::html::names::to_uid;
use crate::dotnet::html::text::{lang, nonempty};
use crate::dotnet::html::types::Item;
use crate::dotnet::raw::attrs::TpId;
use crate::dotnet::raw::node::{Node, Syntax};
use crate::dotnet::raw::types::{RawParam, RawReturn, TypeObj};
use crate::dotnet::text::brackets::skip_attrs;
use crate::dotnet::text::leading::{leading, param_list};
use crate::dotnet::text::split::split_args;
use serde_json::json;

/// Whether the member takes a parameter list, and its parameters with ids from the uid
/// where the counts agree, else from the displayed types.
pub(crate) fn params_of(
    uid: &str,
    kind: &str,
    rest: &str,
    p: &Item,
    scope: &[String],
) -> (bool, Vec<RawParam>) {
    let takes = matches!(kind, "constructor" | "method" | "operator")
        || (kind == "property" && rest.contains("this["));
    let items = match takes.then(|| param_list(rest).map(split_args)).flatten() {
        Some(items) => items,
        None => return (false, vec![]),
    };
    let from_uid = uid_params(uid).filter(|u| u.len() == items.len());
    let mut is_ext = false;
    let mut params = vec![];
    for (i, item) in items.iter().enumerate() {
        let (modifier, ty, name) = item_parts(item);
        if i == 0 && modifier.as_deref() == Some("this") {
            is_ext = true;
        }
        let uid_text = match &from_uid {
            Some(u) => u[i].clone(),
            None => to_uid(&ty, &p.sig.links, scope),
        };
        params.push(RawParam {
            id: name,
            ty: Some(TypeObj {
                uid: uid_text,
                full_name: vec![lang(&ty)],
            }),
        });
    }
    (is_ext, params)
}

pub(crate) fn member_node(p: &Item, m: &Item, uid: &str, kind: &'static str) -> Node {
    let mut scope = p.sig.tparams.clone();
    scope.extend(m.sig.tparams.iter().cloned());
    let (_, _, rest) = leading(skip_attrs(&m.sig.decl));
    let (is_ext, params) = params_of(uid, kind, rest, p, &scope);
    let ret = return_text(rest, kind)
        .filter(|t| t != "void")
        .map(|t| RawReturn {
            ty: Some(TypeObj {
                uid: to_uid(&t, &p.sig.links, &scope),
                full_name: vec![lang(&t)],
            }),
        });
    Node {
        uid: uid.into(),
        kind: kind.into(),
        parent: json!(p.path),
        syntax: Some(Syntax {
            content: vec![lang(&m.sig.decl)],
            parameters: params,
            ret,
            type_params: m
                .sig
                .tparams
                .iter()
                .map(|t| TpId { id: t.clone() })
                .collect(),
        }),
        attributes: leading_attrs(&m.sig.decl),
        summary: nonempty(m.docs.as_deref().unwrap_or("")),
        is_extension_method: is_ext,
        ..Default::default()
    }
}
