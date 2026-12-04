//! The raw form of a member that the deduplicated accessors keep under `dedupedMembers`: its name,
//! docs, badges and signature, written the way the page dump wrote them.

use crate::base::html::Entry;
use crate::languages::dart::package::{Ctor, Flags, Param, Sig, TypeParam};
use serde_json::{Map, Value, json};

/// A member as the page dump wrote it: its name, docs, badges and signature.
pub(super) fn raw_member(e: &Entry<Sig>) -> Value {
    let s = &e.sig;
    let mut o = Map::new();
    o.insert("name".into(), json!(e.name));
    if let Some(d) = &e.docs {
        o.insert("doc".into(), json!(d));
    }
    if s.deprecated {
        o.insert("deprecated".into(), json!(true));
    }
    if !s.type_params.is_empty() {
        let tps: Vec<Value> = s.type_params.iter().map(raw_type_param).collect();
        o.insert("typeParameters".into(), Value::Array(tps));
    }
    flags(&mut o, &s.flags);
    if !e.labels.is_empty() {
        o.insert("annotations".into(), json!(e.labels));
    }
    if let Some(ps) = &s.params {
        o.insert(
            "parameters".into(),
            Value::Array(ps.iter().map(raw_param).collect()),
        );
    }
    if let Some(c) = s.ctor {
        let kind = if c == Ctor::Factory {
            "factory"
        } else {
            "generative"
        };
        o.insert("ctorKind".into(), json!(kind));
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
    if let Some(d) = &s.declared_in {
        o.insert("declaredIn".into(), json!(d));
    }
    Value::Object(o)
}

fn flags(o: &mut Map<String, Value>, f: &Flags) {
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

fn raw_type_param(t: &TypeParam) -> Value {
    match &t.bound {
        Some(b) => json!({"name": t.name, "bound": b}),
        None => json!({"name": t.name}),
    }
}

fn raw_param(p: &Param) -> Value {
    let mut o = Map::new();
    o.insert("name".into(), json!(p.name));
    o.insert("kind".into(), json!(p.kind.name()));
    if let Some(t) = &p.ty {
        o.insert("type".into(), json!(t));
    }
    if let Some(d) = &p.default {
        o.insert("default".into(), json!(d));
    }
    Value::Object(o)
}
