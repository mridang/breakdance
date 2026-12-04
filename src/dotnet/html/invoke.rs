//! Builds the Invoke node of a delegate from its page.

use crate::dotnet::html::names::to_uid;
use crate::dotnet::html::params::params_of;
use crate::base::html::Source;
use crate::dotnet::html::text::{all, lang};
use crate::dotnet::html::types::Item;
use crate::dotnet::raw::node::{Node, Syntax};
use crate::dotnet::raw::types::{RawReturn, TypeObj};
use crate::dotnet::text::brackets::skip_attrs;
use crate::dotnet::text::leading::leading;
use scraper::ElementRef;
use serde_json::json;

/// The `Invoke` of a delegate page, from its declaration (`public delegate void D(int x)`).
pub(crate) fn invoke_node(p: &Item) -> Option<Node> {
    let (_, _, rest) = leading(skip_attrs(&p.sig.decl));
    let rest = rest.strip_prefix("delegate ")?.trim_start();
    let paren = rest.find('(')?;
    let head = rest[..paren].trim();
    let ret = head
        .rfind(char::is_whitespace)
        .map_or("", |i| head[..i].trim());
    let content = format!("public {ret} Invoke{}", &rest[paren..]);
    let uid = format!("{}.Invoke", p.path);
    let (_, _, sig) = leading(&content);
    let scope = p.sig.tparams.clone();
    let (is_ext, params) = params_of(&uid, "method", sig, p, &scope);
    Some(Node {
        uid: uid.clone(),
        kind: "method".into(),
        parent: json!(p.path),
        syntax: Some(Syntax {
            content: vec![lang(&content)],
            parameters: params,
            ret: (!ret.is_empty() && ret != "void").then(|| RawReturn {
                ty: Some(TypeObj {
                    uid: to_uid(ret, &p.sig.links, &scope),
                    full_name: vec![lang(ret)],
                }),
            }),
            type_params: vec![],
        }),
        is_extension_method: is_ext,
        ..Default::default()
    })
}

pub(crate) fn names_in(e: ElementRef) -> Vec<String> {
    all(e, "span.parametername")
        .into_iter()
        .map(|e| Source::Text.read(e))
        .collect()
}
