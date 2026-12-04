//! The `ext` map of a symbol: the input values the model keeps beside its converted fields. Values
//! are built here as typed [`Field`]s and turned into JSON in one place, [`Ext::into_values`]. This
//! is the only file of the PHP adapter that builds JSON.

use crate::model::TypeRef;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// One value of `ext`, typed. Only [`Field::into_value`] builds a JSON value.
pub(crate) enum Field {
    /// A string.
    Text(String),
    /// A boolean.
    Flag(bool),
    /// A non-negative number.
    Number(u64),
    /// A named group of values.
    Object(BTreeMap<String, Field>),
    /// An ordered list of values.
    Array(Vec<Field>),
    /// A converted type.
    Type(TypeRef),
}

impl Field {
    /// The JSON value of the field.
    fn into_value(self) -> Value {
        match self {
            Field::Text(s) => Value::String(s),
            Field::Flag(b) => Value::Bool(b),
            Field::Number(n) => Value::from(n),
            Field::Object(fields) => Value::Object(
                fields
                    .into_iter()
                    .map(|(k, v)| (k, v.into_value()))
                    .collect::<Map<String, Value>>(),
            ),
            Field::Array(items) => Value::Array(items.into_iter().map(Field::into_value).collect()),
            Field::Type(t) => serde_json::to_value(t).unwrap_or(Value::Null),
        }
    }
}

/// The `ext` values of one symbol, keyed by the names the input fields carry. Each method takes the
/// map and gives back the map with the value added, so a symbol's `ext` is built in one chain.
#[derive(Default)]
pub(crate) struct Ext(BTreeMap<String, Field>);

impl Ext {
    /// The map with `key` set to `field`.
    pub(crate) fn set(self, key: &str, field: Field) -> Self {
        Ext(self
            .0
            .into_iter()
            .chain([(key.to_string(), field)])
            .collect())
    }

    /// The map with `key` set when there is a value, and unchanged otherwise.
    pub(crate) fn set_some(self, key: &str, field: Option<Field>) -> Self {
        match field {
            Some(f) => self.set(key, f),
            None => self,
        }
    }

    /// The map with a flag set to true. A false flag is not kept, so the model holds only the flags
    /// that apply.
    pub(crate) fn flag(self, key: &str, on: bool) -> Self {
        if on {
            self.set(key, Field::Flag(true))
        } else {
            self
        }
    }

    /// The map with the visibility, docblock and nullable flags of a symbol. The visibility is kept
    /// only when it is given, and the nullable flags only when they are true.
    pub(crate) fn raw(
        self,
        vis: &str,
        doc: Option<&str>,
        type_nullable: bool,
        return_nullable: bool,
    ) -> Self {
        self.set_some(
            "visibility",
            (!vis.is_empty()).then(|| Field::Text(vis.to_string())),
        )
        .set_some("docComment", doc.map(|d| Field::Text(d.to_string())))
        .flag("type_nullable", type_nullable)
        .flag("returnType_nullable", return_nullable)
    }

    /// The values as JSON, the form `Symbol::ext` holds.
    pub(crate) fn into_values(self) -> BTreeMap<String, Value> {
        self.0
            .into_iter()
            .map(|(k, f)| (k, f.into_value()))
            .collect()
    }
}
