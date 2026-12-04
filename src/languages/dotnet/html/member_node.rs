//! The raw node of a member of a type page.

use super::leading_attrs::LeadingAttrs;
use super::sig::Item;
use super::signature::Signature;
use crate::languages::dotnet::raw::attrs::TpId;
use crate::languages::dotnet::raw::node::{Lang, Node, Syntax};
use crate::languages::dotnet::raw::types::{RawParam, RawReturn, TypeObj};
use crate::languages::dotnet::text::brackets::skip_attrs;
use crate::languages::dotnet::text::leading::leading;

/// A member heading of a type page, with its uid and kind, inside its owning type.
pub(crate) struct MemberNode<'a> {
    pub(crate) owner: &'a Item,
    pub(crate) member: &'a Item,
    pub(crate) uid: &'a str,
    pub(crate) kind: &'static str,
}

impl MemberNode<'_> {
    /// The member node, its signature and attributes read from its declaration.
    pub(crate) fn node(&self) -> Node {
        let decl = self.member.sig.decl.as_str();
        let mut scope = self.owner.sig.tparams.clone();
        scope.extend(self.member.sig.tparams.iter().cloned());
        let (_, _, rest) = leading(skip_attrs(decl));
        let sig = Signature::member(self.uid, self.kind, rest, &self.owner.sig.links, &scope);
        Node {
            uid: self.uid.into(),
            kind: self.kind.into(),
            parent: Some(self.owner.path.clone()),
            syntax: Some(Syntax {
                content: vec![Lang::csharp(decl)],
                parameters: raw_params(&sig),
                ret: raw_return(&sig),
                type_params: self
                    .member
                    .sig
                    .tparams
                    .iter()
                    .map(|t| TpId { id: t.clone() })
                    .collect(),
            }),
            attributes: LeadingAttrs(decl).read(),
            summary: non_empty(self.member.docs.as_deref().unwrap_or("")),
            is_extension_method: sig.is_extension(),
            ..Default::default()
        }
    }
}

/// The raw parameters of a signature, with each type's uid and displayed text.
fn raw_params(sig: &Signature) -> Vec<RawParam> {
    sig.params
        .iter()
        .map(|p| RawParam {
            id: p.name.clone(),
            ty: Some(TypeObj {
                uid: p.ty.uid.clone(),
                full_name: vec![Lang::csharp(&p.ty.text)],
            }),
        })
        .collect()
}

/// The raw return of a signature, when the member returns a type.
fn raw_return(sig: &Signature) -> Option<RawReturn> {
    sig.returns.as_ref().map(|t| RawReturn {
        ty: Some(TypeObj {
            uid: t.uid.clone(),
            full_name: vec![Lang::csharp(&t.text)],
        }),
    })
}

/// The text when it is not empty; the model keeps no summary for empty docs.
pub(crate) fn non_empty(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_string())
}
