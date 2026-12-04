//! Rules for a callable member added to a type that other code implements or inherits.

use crate::ir::rule::Severity;
use crate::ir::vocab::SymbolKind;
use crate::languages::dotnet::rules::compare::is_callable_member;
use crate::languages::dotnet::rules::hit::Hit;
use crate::languages::dotnet::rules::side::Side;
use crate::languages::dotnet::rules::spec::Spec;

/// Catches a new callable member on an existing interface, or an abstract member on an existing
/// base type.
///
/// Old: `public interface ITransport { Task Send(); }`. New: the same interface also declares
/// `Task Close();`.
///
/// Why it breaks users: every class that implements `ITransport` now misses `Close` and no longer
/// compiles. An added abstract member in a base class breaks its subclasses in the same way.
///
/// Exceptions: a new type (its parent is not API on the old side), a static member, a member
/// with a default implementation (`default` in an interface), and a member that is not API.
pub(crate) struct InterfaceMemberAdded;

impl Spec for InterfaceMemberAdded {
    const ID: &'static str = "INTERFACE_MEMBER_ADDED";
    const SEVERITY: Severity = Severity::Breaking;
    const MESSAGE: &'static str =
        "{kind} {symbol} was added to a type that others implement or inherit";

    fn hits(old: &Side, new: &Side) -> Vec<Hit> {
        let mut out = Vec::new();
        for (qualified, n) in new {
            if old.contains_key(qualified)
                || !n.is_api()
                || !is_callable_member(n.kind)
                || n.has("static")
            {
                continue;
            }
            let Some(parent) = n.parent.as_ref().and_then(|p| old.get(p)) else {
                continue;
            };
            if !parent.is_api() {
                continue;
            }
            let obliges_implementers =
                parent.kind == Some(SymbolKind::Interface) && !n.has("default");
            let abstract_in_base = n.has("abstract");
            if obliges_implementers || abstract_in_base {
                out.push(n.hit(Vec::new()));
            }
        }
        out
    }
}
