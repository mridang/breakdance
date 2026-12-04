//! The raw node of a type page, with its members, or its invoke for a delegate, nested in it.

use super::delegate_invoke::DelegateInvoke;
use super::leading_attrs::LeadingAttrs;
use super::member_node::{MemberNode, non_empty};
use super::sig::Item;
use crate::languages::dotnet::raw::attrs::TpId;
use crate::languages::dotnet::raw::node::{Lang, Node, Syntax};
use crate::model::Unresolved;

/// One type entry and the uid of the type that encloses it, if any.
pub(crate) struct TypeNode<'a> {
    pub(crate) item: &'a Item,
    pub(crate) parent: Option<String>,
}

impl TypeNode<'_> {
    /// The raw node of the type. Problems with a member are pushed onto `unresolved`.
    pub(crate) fn node(&self, unresolved: &mut Vec<Unresolved>) -> Node {
        let p = self.item;
        let children = if p.kind == "delegate" {
            DelegateInvoke::read(&p.sig.decl, &p.path)
                .map(|d| d.node(p))
                .into_iter()
                .collect()
        } else {
            self.members(unresolved)
        };
        Node {
            uid: p.path.clone(),
            kind: p.kind.into(),
            parent: self.parent.clone(),
            namespace: non_empty(&p.sig.namespace),
            syntax: Some(Syntax {
                content: vec![Lang::csharp(&p.sig.decl)],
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
            attributes: LeadingAttrs(&p.sig.decl).read(),
            inheritance: p.bases.clone(),
            implements: p.sig.implements.clone(),
            assemblies: non_empty(&p.sig.assembly).into_iter().collect(),
            summary: non_empty(p.docs.as_deref().unwrap_or("")),
            values_unrendered: p.kind == "enum",
            ..Default::default()
        }
    }

    /// The member nodes, in page order. A section with no kind is skipped and reported.
    fn members(&self, unresolved: &mut Vec<Unresolved>) -> Vec<Node> {
        let p = self.item;
        let mut children = vec![];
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
                Some(u) => children.push(
                    MemberNode {
                        owner: p,
                        member: m,
                        uid: u,
                        kind,
                    }
                    .node(),
                ),
                None => children.push(case_row(p, m)),
            }
        }
        children
    }
}

/// An enum case row: a field named by its declaration text, with no uid of its own.
fn case_row(owner: &Item, m: &Item) -> Node {
    Node {
        uid: format!("{}.{}", owner.path, m.sig.decl),
        kind: "field".into(),
        parent: Some(owner.path.clone()),
        syntax: Some(Syntax {
            content: vec![Lang::csharp(&m.sig.decl)],
            ..Default::default()
        }),
        ..Default::default()
    }
}
