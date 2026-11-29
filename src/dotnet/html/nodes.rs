//! Turns parsed pages into the raw nodes the shared conversion reads.

use crate::dotnet::html::attrs::leading_attrs;
use crate::dotnet::html::invoke::invoke_node;
use crate::dotnet::html::params::member_node;
use crate::dotnet::html::text::{lang, nonempty};
use crate::dotnet::html::types::Page;
use crate::dotnet::raw::attrs::TpId;
use crate::dotnet::raw::node::{Node, Syntax};
use crate::model::*;
use serde_json::{Value, json};

/// Nodes for the JSON path's builder, one per type, with members nested as DocFX has them.
pub(crate) fn nodes(pages: &[Page]) -> (Vec<Node>, Vec<Unresolved>) {
    let uids: Vec<&str> = pages.iter().map(|p| p.uid.as_str()).collect();
    let mut out = vec![];
    let mut unresolved = vec![];
    for p in pages {
        let parent = uids
            .iter()
            .copied()
            .filter(|u: &&str| {
                p.uid.len() > u.len() && p.uid.starts_with(*u) && p.uid[u.len()..].starts_with('.')
            })
            .max_by_key(|u| u.len());
        let mut children = vec![];
        if p.kind == "delegate" {
            children.extend(invoke_node(p));
        } else {
            for m in &p.members {
                let Some(kind) = m.kind else {
                    unresolved.push(Unresolved {
                        symbol: m.uid.clone(),
                        reason: "DocFX HTML section not read, member skipped".into(),
                    });
                    continue;
                };
                match &m.uid {
                    Some(u) => children.push(member_node(p, m, u, kind)),
                    None => children.push(Node {
                        uid: format!("{}.{}", p.uid, m.decl),
                        kind: "field".into(),
                        parent: json!(p.uid),
                        syntax: Some(Syntax {
                            content: vec![lang(&m.decl)],
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                }
            }
        }
        out.push(Node {
            uid: p.uid.clone(),
            kind: p.kind.into(),
            parent: parent.map_or(Value::Null, |x| json!(x)),
            namespace: nonempty(&p.namespace).map_or(Value::Null, |ns| json!({"uid": ns})),
            syntax: Some(Syntax {
                content: vec![lang(&p.decl)],
                parameters: vec![],
                ret: None,
                type_params: p.tparams.iter().map(|t| TpId { id: t.clone() }).collect(),
            }),
            children,
            attributes: leading_attrs(&p.decl),
            inheritance: p.inherits.iter().map(|x| json!(x)).collect(),
            implements: p.implements.iter().map(|x| json!(x)).collect(),
            assemblies: nonempty(&p.assembly).into_iter().collect(),
            summary: nonempty(&p.docs),
            values_unrendered: p.kind == "enum",
            ..Default::default()
        });
    }
    (out, unresolved)
}
