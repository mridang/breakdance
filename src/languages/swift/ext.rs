//! The one place where Swift builds JSON values: the extension map of a symbol and the raw
//! records kept in it. Everything else in the adapter works with typed values.

use crate::languages::swift::dump::{Availability, Frag, GConstraint, Generics, Graph, Rel, Sym};
use serde_json::{Value, json};

/// A string value.
pub(crate) fn text(s: &str) -> Value {
    json!(s)
}

/// A list of values, in the order given.
pub(crate) fn array(items: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(items.into_iter().collect())
}

/// The availability entries of a symbol, as the symbol record writes them.
pub(crate) fn availability(list: &[Availability]) -> Value {
    array(list.iter().map(|a| {
        let mut record = json!({"domain": a.domain});
        if let Some(v) = a.introduced {
            record["introduced"] = json!({"major": v.major, "minor": v.minor});
        }
        if a.unconditionally_deprecated {
            record["isUnconditionallyDeprecated"] = json!(true);
        }
        record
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
    let mut record = json!({
        "kind": {"identifier": s.kind.identifier},
        "identifier": {"precise": s.identifier.precise},
        "pathComponents": s.path,
        "accessLevel": s.access,
        "declarationFragments": array(s.decl.iter().map(fragment)),
        "availability": availability(&s.availability),
    });
    if let Some(g) = &s.generics {
        record["swiftGenerics"] = generics(g);
    }
    if let Some(doc) = &s.doc {
        let lines = array(doc.lines.iter().map(|l| json!({"text": l.text})));
        record["docComment"] = json!({"lines": lines});
    }
    record
}

/// The raw record of a relationship, as the symbol-graph format writes it.
pub(crate) fn relation(r: &Rel) -> Value {
    let mut record = json!({"kind": r.kind, "source": r.source, "target": r.target});
    if let Some(fallback) = &r.fallback {
        record["targetFallback"] = json!(fallback);
    }
    record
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
    let mut record = json!({"kind": f.kind, "spelling": f.spelling});
    if let Some(precise) = &f.precise {
        record["preciseIdentifier"] = json!(precise);
    }
    record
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
