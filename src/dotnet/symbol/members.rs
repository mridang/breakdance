//! Builds the symbol of one member from its node and owner.

use crate::dotnet::attrs::nullable::nullable_context;
use crate::dotnet::clr::names::clr_text;
use crate::dotnet::ctx::ctx::Ctx;
use crate::dotnet::ctx::scope::{Scope, names_of, type_ref};
use crate::dotnet::member::callable::callable;
use crate::dotnet::member::naming::member_name;
use crate::dotnet::raw::node::Node;
use crate::dotnet::symbol::accessors::attach_accessors;
use crate::dotnet::symbol::generics::type_params;
use crate::dotnet::symbol::member_fields::{annotate_member, attach_modifiers};
use crate::dotnet::symbol::member_id::member_id;
use crate::dotnet::symbol::member_kind::member_kind;
use crate::dotnet::symbol::member_sig::{attach_params, attach_signature, attach_value};
use crate::dotnet::symbol::member_vis::member_visibility;
use crate::dotnet::text::brackets::skip_attrs;
use crate::dotnet::text::csharp::content_csharp;
use crate::dotnet::text::leading::leading;
use crate::dotnet::text::visibility::vis_of;
use crate::model::*;
use serde_json::json;

/// Where a member sits: its owning type node, the type's scope and its visibility and kind.
#[derive(Clone, Copy)]
pub(crate) struct MemberSite<'a> {
    pub(crate) owner: &'a Node,
    pub(crate) scope: &'a Scope,
    pub(crate) context: Option<u8>,
    pub(crate) type_vis: Visibility,
    pub(crate) sealed_or_static: bool,
    pub(crate) type_kind: Kind,
}

/// Builds the symbol for one member, or `None` when the member kind is not known.
pub(crate) fn member_symbol(
    c: &Ctx,
    site: MemberSite,
    m: &Node,
    unresolved: &mut Vec<Unresolved>,
) -> Option<Symbol> {
    let owner = site.owner.uid.as_str();
    let name = member_name(&m.uid, owner);
    let (vis_kw, mods, rest) = leading(skip_attrs(content_csharp(&m.syntax)));
    let member_ctx = nullable_context(&m.attributes).or(site.context);
    let kind = member_kind(m, &mods, site.type_kind == Kind::Enum, unresolved)?;

    let mut mscope = site.scope.clone();
    mscope.mps = m
        .syntax
        .as_ref()
        .map(|s| names_of(&s.type_params))
        .unwrap_or_default();

    let vis_defaulted = vis_kw.is_none();
    let raw_vis = vis_kw.unwrap_or_else(|| {
        if site.type_kind == Kind::Enum || site.type_kind == Kind::Interface {
            "public".into()
        } else {
            "private".into()
        }
    });
    let vis = member_visibility(site.type_vis, site.sealed_or_static, vis_of(&raw_vis));

    let callable_kind = matches!(kind, Kind::Constructor | Kind::Method);
    let indexer = m.kind == "property" && rest.contains("this[");
    let sig =
        (callable_kind || indexer || m.syntax.as_ref().is_some_and(|s| !s.parameters.is_empty()))
            .then(|| callable(c, m, &mscope, member_ctx));

    let ret_uid = m
        .syntax
        .as_ref()
        .and_then(|s| s.ret.as_ref())
        .and_then(|r| r.ty.as_ref());
    let ret_clr = ret_uid.map(|t| clr_text(&t.uid, &mscope.tps, &mscope.mps));
    let mid = member_id(owner, &name, mscope.mps.len(), &ret_clr, &sig);

    let mut s = Symbol::new(mid.clone(), kind, name.clone());
    s.parent = Some(owner.to_string());
    s.visibility = vis;
    attach_modifiers(&mut s, &mods);
    annotate_member(&mut s, m, &raw_vis, vis_defaulted);
    if m.kind == "property" {
        attach_accessors(&mut s, rest, &raw_vis);
    }
    s.type_params = type_params(c, m.syntax.as_ref(), rest, &mscope, &[]);

    let returns = ret_uid.map(|r| type_ref(c, r, &mscope, member_ctx));
    if let Some(r) = &returns {
        s.ext.insert("returnNullable".into(), json!(r.nullable));
    }
    attach_params(&mut s, &sig, &mid, unresolved);
    let void = ret_uid.is_none_or(|r| r.uid == "System.Void");
    attach_signature(&mut s, kind, indexer, sig, void, returns);
    attach_value(&mut s, kind, rest);
    Some(s)
}
