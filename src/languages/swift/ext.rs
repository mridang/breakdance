//! The one place where Swift builds JSON values: the extension map of a symbol and the raw records
//! kept in it. Everything else in the adapter works with typed values.

use super::model::{Availability, Frag, GConstraint, Generics, Graph, Rel, Sym};
use serde_json::json;
use std::collections::BTreeMap;

pub(crate) use serde_json::Value;

/// The `ext` entries of one symbol, keyed by name.
pub(crate) type Ext = BTreeMap<String, Value>;

/// A string value.
pub(crate) fn text(s: &str) -> Value {
    json!(s)
}

/// A list of values, in the order given.
pub(crate) fn array(items: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(items.into_iter().collect())
}

/// A JSON object with the entries given, in the order given.
fn object(entries: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

/// The availability entries of a symbol, as the symbol record writes them.
pub(crate) fn availability(list: &[Availability]) -> Value {
    array(list.iter().map(|a| {
        object(
            [("domain", json!(a.domain))]
                .into_iter()
                .chain(
                    a.introduced
                        .map(|v| ("introduced", json!({"major": v.major, "minor": v.minor}))),
                )
                .chain(
                    a.unconditionally_deprecated
                        .then(|| ("isUnconditionallyDeprecated", json!(true))),
                ),
        )
    }))
}

/// The constraints a symbol declares beyond its parameter bounds.
pub(crate) fn constraints<'a>(items: impl IntoIterator<Item = &'a GConstraint>) -> Value {
    array(
        items
            .into_iter()
            .map(|c| json!({"kind": c.kind, "lhs": c.lhs, "rhs": c.rhs})),
    )
}

/// The raw record of a symbol, as the symbol-graph format writes it.
pub(crate) fn symbol(s: &Sym) -> Value {
    object(
        [
            ("kind", json!({"identifier": s.kind.identifier})),
            ("identifier", json!({"precise": s.identifier.precise})),
            ("pathComponents", json!(s.path)),
            ("accessLevel", json!(s.access)),
            ("declarationFragments", array(s.decl.iter().map(fragment))),
            ("availability", availability(&s.availability)),
        ]
        .into_iter()
        .chain(s.generics.as_ref().map(|g| ("swiftGenerics", generics(g))))
        .chain(s.doc.as_ref().map(|doc| {
            let lines = array(doc.lines.iter().map(|l| json!({"text": l.text})));
            ("docComment", json!({"lines": lines}))
        })),
    )
}

/// The raw record of a relationship, as the symbol-graph format writes it.
pub(crate) fn relation(r: &Rel) -> Value {
    object(
        [
            ("kind", json!(r.kind)),
            ("source", json!(r.source)),
            ("target", json!(r.target)),
        ]
        .into_iter()
        .chain(
            r.fallback
                .as_ref()
                .map(|fallback| ("targetFallback", json!(fallback))),
        ),
    )
}

/// The header of a graph and its module, as the converter keeps them.
pub(crate) fn graph_head(g: &Graph) -> Value {
    let metadata = g.metadata.as_ref().map(|m| {
        let version = m
            .format_version
            .map(|v| json!({"major": v.major, "minor": v.minor, "patch": v.patch}));
        json!({"formatVersion": version, "generator": m.generator})
    });
    json!({"metadata": metadata, "module": {"name": g.module.name, "platform": {}}})
}

/// One declaration token: its class, its spelling and the USR it refers to, when it has one.
fn fragment(f: &Frag) -> Value {
    object(
        [("kind", json!(f.kind)), ("spelling", json!(f.spelling))]
            .into_iter()
            .chain(
                f.precise
                    .as_ref()
                    .map(|precise| ("preciseIdentifier", json!(precise))),
            ),
    )
}

/// The generic parameters and the constraints of a declaration.
fn generics(g: &Generics) -> Value {
    let parameters = array(
        g.parameters
            .iter()
            .map(|p| json!({"name": p.name, "index": p.index, "depth": p.depth})),
    );
    json!({"parameters": parameters, "constraints": constraints(&g.constraints)})
}
