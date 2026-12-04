//! The `ext` values of a symbol: the raw fields each page object carries, so nothing read from
//! the page is lost, and the markers the adapter adds. The model stores `ext` as JSON values, so
//! this is where they are built.

use crate::model::Symbol;
use crate::python::html::{Item, Object, Parameter};
use serde_json::{Map, Value};

/// Keeps every raw field of `o` except its members under an `ext` key of the same name. Existing
/// keys win.
pub(super) fn stash(s: &mut Symbol, o: &Object) {
    for (k, v) in raw_fields(o) {
        s.ext.entry(k).or_insert(v);
    }
}

/// The object's labels under `ext.labels`, when it has any.
pub(super) fn put_labels(s: &mut Symbol, o: &Object) {
    if !o.labels.is_empty() {
        s.ext.insert("labels".into(), Value::from(o.labels.clone()));
    }
}

/// The object as one raw JSON value, members included. Used for `__all__`, which is kept whole.
pub(super) fn raw_object(o: &Object) -> Value {
    let mut m: Map<String, Value> = raw_fields(o).into_iter().collect();
    if !o.members.is_empty() {
        let members: Map<String, Value> = o
            .members
            .iter()
            .map(|(n, c)| (n.clone(), raw_object(c)))
            .collect();
        m.insert("members".into(), Value::Object(members));
    }
    Value::Object(m)
}

/// Records on every symbol the fields the pages do not carry.
pub(super) fn mark_missing(symbols: &mut [Symbol], missing: &[&str]) {
    for s in symbols {
        s.ext
            .insert("htmlMissing".into(), Value::from(missing.to_vec()));
    }
}

/// Records on symbols materialised from a base class the name of that inherited member.
pub(super) fn set_inherited_from(symbols: &mut [Symbol], from: &str) {
    for s in symbols {
        s.ext
            .insert("inherited_from".into(), Value::from(from.to_string()));
    }
}

/// The raw fields of an object: its kind, name, labels, docstring and the fields its kind
/// carries. Members are left out.
fn raw_fields(o: &Object) -> Vec<(String, Value)> {
    let mut f = vec![
        ("kind".to_string(), Value::from(o.item.kind_name())),
        ("name".to_string(), Value::from(o.name.as_str())),
    ];
    if !o.labels.is_empty() {
        f.push(("labels".to_string(), Value::from(o.labels.clone())));
    }
    if let Some(d) = &o.docs {
        f.push((
            "docstring".to_string(),
            object([("value", Value::from(d.as_str()))]),
        ));
    }
    match &o.item {
        Item::Module => {}
        Item::Class { bases } => f.push(("bases".to_string(), Value::from(bases.clone()))),
        Item::Function {
            parameters,
            returns,
        } => {
            let params = parameters.iter().map(parameter_value).collect();
            f.push(("parameters".to_string(), Value::Array(params)));
            f.push(("returns".to_string(), opt(returns.as_deref())));
        }
        Item::Attribute { annotation, value } => {
            f.push(("annotation".to_string(), opt(annotation.as_deref())));
            f.push(("value".to_string(), opt(value.as_deref())));
        }
    }
    f
}

fn parameter_value(p: &Parameter) -> Value {
    object([
        ("name", Value::from(p.name.as_str())),
        ("kind", Value::from(p.kind.as_str())),
        ("annotation", opt(p.annotation.as_deref())),
        ("default", opt(p.default.as_deref())),
    ])
}

fn object<const N: usize>(pairs: [(&str, Value); N]) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn opt(v: Option<&str>) -> Value {
    v.map_or(Value::Null, Value::from)
}
