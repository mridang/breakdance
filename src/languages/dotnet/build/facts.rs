//! The facts read from one type declaration: its kind, modifiers, scope, nullability and
//! visibility.

use super::scope::type_scope;
use crate::languages::dotnet::attrs::nullable::nullable_context;
use crate::languages::dotnet::ctx::scope::Scope;
use crate::languages::dotnet::raw::node::Node;
use crate::languages::dotnet::symbol::names::effective_vis;
use crate::languages::dotnet::text::brackets::skip_attrs;
use crate::languages::dotnet::text::csharp::content_csharp;
use crate::languages::dotnet::text::leading::leading;
use crate::languages::dotnet::text::visibility::{rank, vis_of};
use crate::model::{Kind, Visibility};
use std::collections::BTreeMap;

/// What one type declaration says about itself, read once and shared by its symbol and members.
pub(crate) struct TypeFacts<'a> {
    pub(crate) parent_type: Option<&'a str>,
    pub(crate) kind: Kind,
    pub(crate) mods: Vec<String>,
    pub(crate) rest: &'a str,
    pub(crate) is_record: bool,
    pub(crate) scope: Scope,
    pub(crate) context: Option<u8>,
    pub(crate) raw_vis: String,
    pub(crate) vis_defaulted: bool,
    pub(crate) tvis: Visibility,
}

/// Reads the facts of one type declaration from its C# text and raw attributes.
pub(crate) fn type_facts<'a>(t: &'a Node, by_uid: &BTreeMap<&str, &Node>) -> TypeFacts<'a> {
    let decl = skip_attrs(content_csharp(&t.syntax));
    let (vis_kw, mods, rest) = leading(decl);
    let parent_type = t.parent.as_deref().filter(|p| by_uid.contains_key(p));
    let kind = match t.kind.as_str() {
        "class" => Kind::Class,
        "struct" => Kind::Struct,
        "interface" => Kind::Interface,
        "enum" => Kind::Enum,
        _ => Kind::Other,
    };
    let scope = type_scope(t, by_uid, parent_type);
    let context = nullable_context(&t.attributes).or_else(|| {
        parent_type
            .and_then(|p| by_uid.get(p))
            .and_then(|n| nullable_context(&n.attributes))
    });
    let vis_defaulted = vis_kw.is_none();
    let raw_vis = vis_kw.unwrap_or_else(|| {
        if parent_type.is_none() {
            "internal".into()
        } else {
            "private".into()
        }
    });
    let own = vis_of(&raw_vis);
    let tvis = match parent_type {
        Some(pt) => {
            let up = effective_vis(by_uid, Some(pt), 0);
            if rank(up) < rank(own) { up } else { own }
        }
        None => own,
    };
    TypeFacts {
        parent_type,
        kind,
        mods,
        rest,
        is_record: rest.starts_with("record "),
        scope,
        context,
        raw_vis,
        vis_defaulted,
        tvis,
    }
}
