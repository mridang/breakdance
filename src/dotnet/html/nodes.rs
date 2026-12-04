//! Turns parsed pages into the raw nodes the shared conversion reads.

use crate::dotnet::html::attrs::leading_attrs;
use crate::dotnet::html::invoke::invoke_node;
use crate::dotnet::html::params::member_node;
use crate::dotnet::html::text::{lang, nonempty};
use crate::dotnet::html::types::Item;
use crate::dotnet::raw::attrs::TpId;
use crate::dotnet::raw::node::{Node, Syntax};
use crate::model::*;
use serde_json::{Value, json};

/// Nodes for the JSON path's builder, one per type, with members nested as DocFX has them.
pub(crate) fn nodes(pages: &[Item]) -> (Vec<Node>, Vec<Unresolved>) {
    let uids: Vec<&str> = pages.iter().map(|p| p.path.as_str()).collect();
    let mut out = vec![];
    let mut unresolved = vec![];
    for p in pages {
        let parent = uids
            .iter()
            .copied()
            .filter(|u: &&str| {
                p.path.len() > u.len()
                    && p.path.starts_with(*u)
                    && p.path[u.len()..].starts_with('.')
            })
            .max_by_key(|u| u.len());
        let mut children = vec![];
        if p.kind == "delegate" {
            children.extend(invoke_node(p));
        } else {
            for m in &p.members {
                let kind = m.kind;
                if kind.is_empty() {
                    unresolved.push(Unresolved {
                        symbol: m.sig.uid.clone(),
                        reason: "DocFX HTML section not read, member skipped".into(),
                    });
                    continue;
                }
                match &m.sig.uid {
                    Some(u) => children.push(member_node(p, m, u, kind)),
                    None => children.push(Node {
                        uid: format!("{}.{}", p.path, m.sig.decl),
                        kind: "field".into(),
                        parent: json!(p.path),
                        syntax: Some(Syntax {
                            content: vec![lang(&m.sig.decl)],
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                }
            }
        }
        out.push(Node {
            uid: p.path.clone(),
            kind: p.kind.into(),
            parent: parent.map_or(Value::Null, |x| json!(x)),
            namespace: nonempty(&p.sig.namespace).map_or(Value::Null, |ns| json!({"uid": ns})),
            syntax: Some(Syntax {
                content: vec![lang(&p.sig.decl)],
                parameters: vec![],
                ret: None,
                type_params: p
                    .sig
                    .tparams
                    .iter()
                    .map(|t| TpId { id: t.clone() })
                    .collect(),
            }),
            children,
            attributes: leading_attrs(&p.sig.decl),
            inheritance: p.bases.iter().map(|x| json!(x)).collect(),
            implements: p.sig.implements.iter().map(|x| json!(x)).collect(),
            assemblies: nonempty(&p.sig.assembly).into_iter().collect(),
            summary: nonempty(p.docs.as_deref().unwrap_or("")),
            values_unrendered: p.kind == "enum",
            ..Default::default()
        });
    }
    (out, unresolved)
}
