//! The `Invoke` method of a delegate page, read from its declaration (`public delegate void D()`).

use super::sig::Item;
use super::signature::Signature;
use super::typed::Typed;
use crate::languages::dotnet::raw::node::{Lang, Node, Syntax};
use crate::languages::dotnet::raw::types::{RawParam, RawReturn, TypeObj};
use crate::languages::dotnet::text::brackets::skip_attrs;
use crate::languages::dotnet::text::leading::leading;

/// The `Invoke` of a delegate: its uid, its C# text and its displayed return type.
pub(crate) struct DelegateInvoke {
    uid: String,
    content: String,
    ret: String,
}

impl DelegateInvoke {
    /// Reads the invoke of a delegate declaration; `None` when the declaration has no delegate
    /// signature.
    pub(crate) fn read(decl: &str, path: &str) -> Option<Self> {
        let (_, _, rest) = leading(skip_attrs(decl));
        let rest = rest.strip_prefix("delegate ")?.trim_start();
        let paren = rest.find('(')?;
        let head = rest[..paren].trim();
        let ret = head
            .rfind(char::is_whitespace)
            .map_or("", |i| head[..i].trim());
        Some(Self {
            uid: format!("{path}.Invoke"),
            content: format!("public {ret} Invoke{}", &rest[paren..]),
            ret: ret.to_string(),
        })
    }

    /// The node of the invoke, a method of the delegate's page.
    pub(crate) fn node(&self, owner: &Item) -> Node {
        let sig = self.signature(owner);
        let is_extension_method = sig.is_extension();
        Node {
            uid: self.uid.clone(),
            kind: "method".into(),
            parent: Some(owner.path.clone()),
            syntax: Some(Syntax {
                content: vec![Lang::csharp(&self.content)],
                parameters: sig
                    .params
                    .iter()
                    .map(|p| RawParam {
                        id: p.name.clone(),
                        ty: Some(TypeObj {
                            uid: p.ty.uid.clone(),
                            full_name: vec![Lang::csharp(&p.ty.text)],
                        }),
                    })
                    .collect(),
                ret: sig.returns.map(|t: Typed| RawReturn {
                    ty: Some(TypeObj {
                        uid: t.uid,
                        full_name: vec![Lang::csharp(&t.text)],
                    }),
                }),
                type_params: vec![],
            }),
            is_extension_method,
            ..Default::default()
        }
    }

    fn signature(&self, owner: &Item) -> Signature {
        let (_, _, rest) = leading(&self.content);
        let scope = owner.sig.tparams.clone();
        Signature {
            params: super::param::Param::list(&self.uid, "method", rest, &owner.sig.links, &scope),
            returns: (!self.ret.is_empty() && self.ret != "void")
                .then(|| Typed::read(self.ret.clone(), &owner.sig.links, &scope)),
        }
    }
}
