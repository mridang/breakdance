//! The `ext` map of a symbol: the input values the model keeps beside its converted fields. Values
//! are built here as typed [`Field`]s and turned into JSON in one place, [`Ext::into_values`].

use crate::languages::php::input::Ty;
use crate::model::TypeRef;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// One value of `ext`, typed. Only [`Field::into_value`] builds a JSON value.
pub(crate) enum Field {
    Text(String),
    Flag(bool),
    Number(u64),
    Object(BTreeMap<String, Field>),
    Array(Vec<Field>),
    Type(TypeRef),
}

impl Field {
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

/// The `ext` values of one symbol, keyed by the names the input fields carry.
#[derive(Default)]
pub(crate) struct Ext(BTreeMap<String, Field>);

impl Ext {
    pub(crate) fn set(&mut self, key: &str, field: Field) {
        self.0.insert(key.to_string(), field);
    }

    /// Sets a flag to true. A false flag is not kept, so the model holds only the flags that apply.
    pub(crate) fn flag(&mut self, key: &str, on: bool) {
        if on {
            self.set(key, Field::Flag(true));
        }
    }

    /// The visibility, docblock and nullable flags of a symbol. The visibility is kept only when
    /// it is given, and the nullable flags only when they are true.
    pub(crate) fn raw(&mut self, vis: &str, doc: Option<&str>, ty: Option<&Ty>, ret: Option<&Ty>) {
        if !vis.is_empty() {
            self.set("visibility", Field::Text(vis.to_string()));
        }
        if let Some(d) = doc {
            self.set("docComment", Field::Text(d.to_string()));
        }
        self.flag("type_nullable", ty.is_some_and(|t| t.nullable));
        self.flag("returnType_nullable", ret.is_some_and(|t| t.nullable));
    }

    /// The values as JSON, the form `Symbol::ext` holds.
    pub(crate) fn into_values(self) -> BTreeMap<String, Value> {
        self.0
            .into_iter()
            .map(|(k, f)| (k, f.into_value()))
            .collect()
    }
}
