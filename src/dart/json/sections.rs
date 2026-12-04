//! The class-like sections of the dump (classes, mixins, enums, extensions, extension types,
//! typedefs and hidden declarations), turned into symbols with their members.

use super::ctx::{Ctx, top_level_id};
use super::helpers::{Obj, b, objs, s};
use super::kinds::kind_of;
use super::members::members;
use super::supertypes::supertypes;
use super::symbol::{base, type_params};
use super::type_ref::type_ref;
use crate::model::*;
use serde_json::json;

/// The sections read for top-level declarations, in order. `hidden` is last, so an exported
/// declaration keeps a name that both lists share.
pub(super) const SECTIONS: [&str; 7] = [
    "classes",
    "mixins",
    "enums",
    "extensions",
    "extensionTypes",
    "typedefs",
    "hidden",
];

/// The symbol of one top-level declaration, with its own fields but not its members. A hidden
/// declaration is declared in a package library but not exported by the entry, so it is not public
/// API.
fn top_level_symbol(sec: &str, d: &Obj, name: &str, id: String, ctx: &Ctx) -> Symbol {
    let mut sym = base(id, kind_of(sec, d), name, d, None, ctx);
    if sec == "hidden" {
        if sym.visibility == Visibility::Public {
            sym.visibility = Visibility::Internal;
        }
        sym.ext.insert("exported".into(), json!(false));
    }
    sym.type_params = type_params(d, ctx);
    sym.supertypes = supertypes(d, ctx);
    if let Some(e) = s(d, "extendedType") {
        sym.supertypes.push(Supertype {
            relation: "on".into(),
            ty: type_ref(e, None, ctx),
        });
    }
    for (key, m) in [
        ("abstract", "abstract"),
        ("sealed", "sealed"),
        ("base", "base"),
        ("final", "final"),
        ("interface", "interface"),
        ("mixinClass", "mixin"),
    ] {
        if b(d, key) {
            sym.modifiers.push(m.to_string());
        }
    }
    if sec == "typedefs" {
        sym.ty = s(d, "aliasedType").map(|t| type_ref(t, None, ctx));
    }
    if sec == "extensionTypes" {
        sym.ext.insert("dartKind".into(), json!("extension_type"));
        if let Some(r) = s(d, "representation") {
            sym.ext.insert("representation".into(), json!(r));
        }
    }
    if let Some(dl) = s(d, "declaredIn") {
        sym.ext.insert("declaredIn".into(), json!(dl));
    }
    sym
}

/// Adds every declaration of the class-like sections, each followed by its members.
pub(super) fn top_level_sections(
    root: &Obj,
    ctx: &Ctx,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    for sec in SECTIONS {
        for d in objs(root, sec) {
            let Some(name) = s(d, "exportedAs").or(s(d, "name")) else {
                unresolved.push(Unresolved {
                    symbol: None,
                    reason: format!("{sec} entry without name"),
                });
                continue;
            };
            let id = top_level_id(sec, d, name, ctx);
            out.push(top_level_symbol(sec, d, name, id.clone(), ctx));
            let is_enum = sec == "enums" || (sec == "hidden" && s(d, "kind") == Some("enum"));
            members(d, &id, is_enum, ctx, out, unresolved);
        }
    }
}
