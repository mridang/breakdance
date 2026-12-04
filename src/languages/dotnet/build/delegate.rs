//! Attaches the signature of a delegate's `Invoke` member to the delegate symbol.

use super::facts::TypeFacts;
use crate::languages::dotnet::ctx::ctx::Ctx;
use crate::languages::dotnet::ctx::scope::type_ref;
use crate::languages::dotnet::member::callable::callable;
use crate::languages::dotnet::member::naming::member_name;
use crate::languages::dotnet::raw::node::Node;
use crate::model::*;

/// Sets the signature of the delegate symbol from its `Invoke` member, when the node has one.
pub(crate) fn attach_invoke(s: &mut Symbol, t: &Node, ctx: &Ctx<'_>, facts: &TypeFacts<'_>) {
    let Some(inv) = t
        .children
        .iter()
        .find(|m| member_name(&m.uid, &t.uid) == "Invoke")
    else {
        return;
    };
    let call = callable(ctx, inv, &facts.scope, facts.context);
    let returns = inv
        .syntax
        .as_ref()
        .and_then(|sy| sy.ret.as_ref())
        .and_then(|r| r.ty.as_ref())
        .filter(|r| r.uid != "System.Void")
        .map(|r| type_ref(ctx, r, &facts.scope, facts.context));
    s.signature = Some(Signature {
        params: call.params,
        returns,
        throws: vec![],
    });
}
