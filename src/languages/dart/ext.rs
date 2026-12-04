//! The extension map of a symbol. This is the one file that writes JSON values into `Symbol.ext`:
//! the facts a symbol keeps that the shared model has no slot for, as named pairs, and the raw form
//! of the members a field's accessors are kept under.

use super::model::{Ctor, Entry, Param, TypeParam};
use crate::model::Symbol;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// One extension entry: its key and its value.
pub(super) type Pair = (&'static str, Value);

/// The symbol with the entries added to its extension map. An entry overrides an existing one of
/// the same key; an absent entry (`None`) adds nothing.
pub(super) fn with(sym: Symbol, pairs: Vec<Option<Pair>>) -> Symbol {
    let added: BTreeMap<String, Value> = pairs
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.to_string(), value))
        .collect();
    Symbol {
        ext: sym.ext.into_iter().chain(added).collect(),
        ..sym
    }
}

/// The docstring as the page wrote it.
pub(super) fn doc(raw: &str) -> Pair {
    ("doc", json!(raw))
}

/// The initializer as the page wrote it.
pub(super) fn initializer(raw: &str) -> Pair {
    ("initializer", json!(raw))
}

/// The kind a declaration is dumped as.
pub(super) fn kind(kind: &str) -> Pair {
    ("kind", json!(kind))
}

/// The id prefix of the library that declares the symbol.
pub(super) fn declared_in(prefix: &str) -> Pair {
    ("declaredIn", json!(prefix))
}

/// Whether the symbol is exported by the entry library.
pub(super) fn exported(exported: bool) -> Pair {
    ("exported", json!(exported))
}

/// An extension type's Dart kind.
pub(super) fn extension_type() -> Pair {
    ("dartKind", json!("extension_type"))
}

/// A top-level getter or setter, which stands for a variable.
pub(super) fn top_level_variable() -> Pair {
    ("topLevelVariable", json!(true))
}

/// How a constructor is made: `generative` or `factory`.
pub(super) fn ctor_kind(kind: &str) -> Pair {
    ("ctorKind", json!(kind))
}

/// The parameters as the page lists them, by name and kind, when there are any.
pub(super) fn parameters(params: &[Param]) -> Option<Pair> {
    (!params.is_empty()).then(|| {
        let list = params
            .iter()
            .map(|p| json!({"name": p.name, "kind": p.kind.name()}))
            .collect();
        ("parameters", Value::Array(list))
    })
}

/// The accessors a declared field stands for, kept aside by the section each came from, when there
/// are any.
pub(super) fn deduped(items: &[(&str, &Entry)]) -> Option<Pair> {
    (!items.is_empty()).then(|| {
        let list = items
            .iter()
            .map(|(section, e)| json!({"section": section, "member": raw_member(e)}))
            .collect();
        ("dedupedMembers", Value::Array(list))
    })
}

/// The entry library, its exports and the libraries its referenced types come from.
pub(super) fn package(
    entry: &str,
    referenced: &BTreeMap<String, Vec<String>>,
) -> Vec<Option<Pair>> {
    let refs: Map<String, Value> = referenced
        .iter()
        .map(|(name, libs)| (name.clone(), json!(libs)))
        .collect();
    vec![
        Some(("entry", json!(entry))),
        Some(("exports", json!([]))),
        Some(("referencedTypes", Value::Object(refs))),
    ]
}

/// A member as the page dump wrote it: its name, docs, badges and signature.
fn raw_member(e: &Entry) -> Value {
    let s = &e.sig;
    let head = [
        Some(("name", json!(e.name))),
        e.docs.as_ref().map(|d| ("doc", json!(d))),
        flag(s.deprecated, "deprecated"),
        (!s.type_params.is_empty()).then(|| {
            let tps = s.type_params.iter().map(raw_type_param).collect();
            ("typeParameters", Value::Array(tps))
        }),
    ];
    let rest = [
        flag(s.flags.is_static, "static"),
        flag(s.flags.is_abstract, "abstract"),
        flag(s.flags.is_const, "const"),
        flag(s.flags.is_final, "final"),
        flag(s.flags.is_late, "late"),
        (!e.labels.is_empty()).then(|| ("annotations", json!(e.labels))),
        s.params.as_ref().map(|ps| {
            let list = ps.iter().map(raw_param).collect();
            ("parameters", Value::Array(list))
        }),
        s.ctor.map(|c| {
            let kind = if c == Ctor::Factory {
                "factory"
            } else {
                "generative"
            };
            ("ctorKind", json!(kind))
        }),
        s.returns.as_ref().map(|v| ("returnType", json!(v))),
        s.ty.as_ref().map(|v| ("type", json!(v))),
        s.init.as_ref().map(|v| ("initializer", json!(v))),
        s.aliased.as_ref().map(|v| ("aliasedType", json!(v))),
        s.declared_in.as_ref().map(|v| ("declaredIn", json!(v))),
    ];
    Value::Object(
        head.into_iter()
            .chain(rest)
            .flatten()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

/// A badge that is set, as `true` under its key; an unset badge adds nothing.
fn flag(on: bool, key: &'static str) -> Option<Pair> {
    on.then(|| (key, json!(true)))
}

/// A type parameter as the page dump wrote it: its name and its bound when it has one.
fn raw_type_param(t: &TypeParam) -> Value {
    match &t.bound {
        Some(b) => json!({"name": t.name, "bound": b}),
        None => json!({"name": t.name}),
    }
}

/// A parameter as the page dump wrote it: its name, kind, type and default when it has them.
fn raw_param(p: &Param) -> Value {
    let head = [
        Some(("name", json!(p.name))),
        Some(("kind", json!(p.kind.name()))),
        p.ty.as_ref().map(|t| ("type", json!(t))),
        p.default.as_ref().map(|d| ("default", json!(d))),
    ];
    Value::Object(
        head.into_iter()
            .flatten()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}
