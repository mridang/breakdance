//! Rules for members: a member that becomes static or instance, and a member added to a type that
//! others can implement.

use super::facts::Facts;
use super::hit::{Hit, at_new, sym_hit};
use crate::ir::vocab::{SymbolKind, Visibility};

/// An instance member becomes static, so `obj.member` stops compiling.
pub(super) fn member_became_static(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| f.new.has_mod(q, "static") && !f.old.has_mod(q, "static"))
        .map(|q| at_new(f, q, "instance -> static"))
        .collect()
}

/// A static member becomes an instance member, so `Type.member` stops compiling.
pub(super) fn member_became_instance(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| f.old.has_mod(q, "static") && !f.new.has_mod(q, "static"))
        .map(|q| at_new(f, q, "static -> instance"))
        .collect()
}

/// A public instance member added to an abstract class or an interface that others can implement
/// (not final, sealed or base): every implementer must now provide it.
pub(super) fn member_added_to_implementable(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for (q, n) in &f.new.syms {
        if f.old.syms.contains_key(q) {
            continue;
        }
        let Some(parent_q) = n.parent.as_ref() else {
            continue;
        };
        let Some(parent) = f.new.syms.get(parent_q) else {
            continue;
        };
        let parent_is_abstract = parent.kind == Some(SymbolKind::Interface)
            || f.new.has_mod(parent_q, "abstract")
            || f.new.has_mod(parent_q, "interface");
        let implementable = matches!(
            parent.kind,
            Some(SymbolKind::Class | SymbolKind::Interface | SymbolKind::Mixin)
        ) && parent_is_abstract
            && !["final", "sealed", "base"]
                .iter()
                .any(|m| f.new.has_mod(parent_q, m))
            && parent.visibility == Some(Visibility::Public)
            && !parent.internal
            && n.visibility == Some(Visibility::Public)
            && !n.internal
            && !["static", "const"].iter().any(|m| f.new.has_mod(q, m))
            && matches!(
                n.kind,
                Some(SymbolKind::Method | SymbolKind::Property | SymbolKind::Field)
            );
        if implementable {
            out.push(sym_hit(n, q, ""));
        }
    }
    out
}
