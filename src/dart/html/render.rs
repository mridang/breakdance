//! Writes a member entry as the dump object the JSON adapter reads.

use super::super::json::Obj;
use super::sig::Sig;
use super::sig::{Ctor, Flags, Param, TypeParam};
use crate::base::html::Entry;
use serde_json::json;

/// The dump object of a member: its name, docs and annotations, then what its typed signature
/// holds.
pub(super) fn render(e: &Entry<Sig>) -> Obj {
    let s = &e.sig;
    let mut o = Obj::new();
    o.insert("name".into(), json!(e.name));
    common(&mut o, e);
    flags(&mut o, &s.flags);
    if !e.labels.is_empty() {
        o.insert("annotations".into(), json!(e.labels));
    }
    if let Some(ps) = &s.params {
        o.insert(
            "parameters".into(),
            json!(ps.iter().map(param).collect::<Vec<_>>()),
        );
    }
    if let Some(c) = s.ctor {
        let k = ["generative", "factory"][matches!(c, Ctor::Factory) as usize];
        o.insert("ctorKind".into(), json!(k));
    }
    for (key, v) in [
        ("returnType", &s.returns),
        ("type", &s.ty),
        ("initializer", &s.init),
        ("aliasedType", &s.aliased),
    ] {
        if let Some(v) = v {
            o.insert(key.into(), json!(v));
        }
    }
    if let Some(d) = &s.declared {
        o.insert("declaredIn".into(), json!(d.declared_in));
    }
    o
}

/// Writes what members and declarations share: the docs, deprecation and type parameters.
pub(super) fn common(o: &mut Obj, e: &Entry<Sig>) {
    if let Some(d) = &e.docs {
        o.insert("doc".into(), json!(d));
    }
    if e.sig.deprecated {
        o.insert("deprecated".into(), json!(true));
    }
    if !e.sig.type_params.is_empty() {
        let tps: Vec<_> = e.sig.type_params.iter().map(type_param).collect();
        o.insert("typeParameters".into(), json!(tps));
    }
}

fn flags(o: &mut Obj, f: &Flags) {
    for (on, key) in [
        (f.is_static, "static"),
        (f.is_abstract, "abstract"),
        (f.is_const, "const"),
        (f.is_final, "final"),
        (f.is_late, "late"),
    ] {
        if on {
            o.insert(key.into(), json!(true));
        }
    }
}

fn type_param(t: &TypeParam) -> Obj {
    let mut o = Obj::new();
    o.insert("name".into(), json!(t.name));
    if let Some(b) = &t.bound {
        o.insert("bound".into(), json!(b));
    }
    o
}

fn param(p: &Param) -> Obj {
    let mut o = Obj::new();
    o.insert("name".into(), json!(p.name));
    o.insert("kind".into(), json!(p.kind.name()));
    for (key, v) in [("type", &p.ty), ("default", &p.default)] {
        if let Some(v) = v {
            o.insert(key.into(), json!(v));
        }
    }
    o
}

#[cfg(test)]
#[path = "render.test.rs"]
mod tests;
