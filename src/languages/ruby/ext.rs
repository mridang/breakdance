//! The one place a symbol's extension map is written. The model keeps the YARD fields that have no
//! slot of their own in `Symbol.ext`, and every value reaches the map through the methods of `Ext`.
//! Each method takes the map by value and returns it, so the converter builds symbols without
//! mutating them. The methods that merge a value into an existing key are the `add_*` ones.

use super::model::{RbSig, Tag, YParam};
use crate::base::html::Entry;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::iter::once;

/// A symbol's extension map, written through typed methods that consume and return it.
pub(crate) struct Ext(BTreeMap<String, Value>);

impl Ext {
    /// Starts from a symbol's extension map.
    pub(crate) fn from_map(map: BTreeMap<String, Value>) -> Self {
        Self(map)
    }

    /// The extension map the writes built.
    pub(crate) fn into_map(self) -> BTreeMap<String, Value> {
        self.0
    }

    /// Stores the value under `key`, replacing any value there.
    fn put(self, key: &str, value: Value) -> Self {
        Self(
            self.0
                .into_iter()
                .chain(once((key.to_string(), value)))
                .collect(),
        )
    }

    /// Stores the text under `key`, replacing any value there.
    pub(crate) fn set_text(self, key: &str, text: &str) -> Self {
        self.put(key, Value::from(text))
    }

    /// Stores the number under `key`, replacing any value there.
    pub(crate) fn set_number(self, key: &str, number: u64) -> Self {
        self.put(key, Value::from(number))
    }

    /// Stores the list of texts under `key`, replacing any value there.
    pub(crate) fn set_texts(self, key: &str, texts: &[&str]) -> Self {
        self.put(key, json!(texts))
    }

    /// Stores the tags under `tags`, unless there are none.
    pub(crate) fn set_tags(self, tags: &[Tag]) -> Self {
        if tags.is_empty() {
            self
        } else {
            self.put("tags", tag_list(tags))
        }
    }

    /// Stores the `@example` tags under `examples` as a list of name and text pairs, unless there
    /// are none.
    pub(crate) fn set_examples(self, tags: &[Tag]) -> Self {
        let examples: Vec<Value> = tags
            .iter()
            .filter(|t| t.tag.as_deref() == Some("example"))
            .map(|t| json!({"name": t.name, "text": t.text}))
            .collect();
        if examples.is_empty() {
            self
        } else {
            self.put("examples", Value::Array(examples))
        }
    }

    /// Stores the text under `key` unless the key already has a value.
    pub(crate) fn keep_text(self, key: &str, text: &str) -> Self {
        if self.0.contains_key(key) {
            self
        } else {
            self.put(key, Value::from(text))
        }
    }

    /// Stores the number under `key` unless the key already has a value.
    pub(crate) fn keep_number(self, key: &str, number: u64) -> Self {
        if self.0.contains_key(key) {
            self
        } else {
            self.put(key, Value::from(number))
        }
    }

    /// Adds the text under `key`; see [`Ext::add`].
    pub(crate) fn add_text(self, key: &str, text: &str) -> Self {
        self.add(key, Value::from(text))
    }

    /// Adds `true` under `key`; see [`Ext::add`].
    pub(crate) fn add_flag(self, key: &str) -> Self {
        self.add(key, Value::Bool(true))
    }

    /// Adds the number under `key`; see [`Ext::add`].
    pub(crate) fn add_number(self, key: &str, number: u64) -> Self {
        self.add(key, Value::from(number))
    }

    /// Adds the parameters under `params`, each as its name and default; see [`Ext::add`].
    pub(crate) fn add_params(self, params: &[YParam]) -> Self {
        if params.is_empty() {
            return self;
        }
        let raw: Vec<Value> = params
            .iter()
            .map(|p| json!({"name": p.name, "default": p.default}))
            .collect();
        self.add("params", Value::Array(raw))
    }

    /// Adds the tags under `tags`; see [`Ext::add`].
    pub(crate) fn add_tags(self, tags: &[Tag]) -> Self {
        if tags.is_empty() {
            self
        } else {
            self.add("tags", tag_list(tags))
        }
    }

    /// Adds a value under `key`. The first value is stored as it is; a later value that differs
    /// from it makes the entry a list of the values seen, and a value already in the list is not
    /// added again.
    fn add(self, key: &str, val: Value) -> Self {
        let merged = match self.0.get(key).cloned() {
            None => val,
            Some(Value::Array(list))
                if list.first().is_some_and(Value::is_array) || !val.is_array() =>
            {
                if list.contains(&val) {
                    Value::Array(list)
                } else {
                    Value::Array(list.into_iter().chain(once(val)).collect())
                }
            }
            Some(current) => {
                if current == val {
                    current
                } else {
                    json!([current, val])
                }
            }
        };
        self.put(key, merged)
    }
}

/// Stores the raw YARD method fields that have no model slot.
pub(crate) fn yard_method_ext(ext: Ext, m: &Entry<RbSig>) -> Ext {
    let s = &m.sig;
    let ext = ext.add_text("scope", s.scope.word());
    let ext = s
        .visibility
        .into_iter()
        .fold(ext, |ext, v| ext.add_text("visibility", v.word()));
    let ext = ext.add_text("path", &m.path);
    let ext = s.file.iter().fold(ext, |ext, f| ext.add_text("file", f));
    let ext = s
        .line
        .into_iter()
        .fold(ext, |ext, l| ext.add_number("line", l));
    let ext = if s.explicit {
        ext.add_flag("explicit")
    } else {
        ext
    };
    let ext = if s.accessor {
        ext.add_flag("attr")
    } else {
        ext
    };
    let ext = ext.add_params(&s.params);
    ext.add_tags(&s.tags)
}

/// How a list of YARD tags is written into the extension map: each tag is an object holding the
/// fields it has.
fn tag_list(tags: &[Tag]) -> Value {
    Value::Array(tags.iter().map(tag_object).collect())
}

/// One YARD tag as an object: each of its fields is present only when it has a value.
fn tag_object(t: &Tag) -> Value {
    let fields: Map<String, Value> = t
        .tag
        .iter()
        .map(|v| ("tag".to_string(), Value::from(v.as_str())))
        .chain(
            t.name
                .iter()
                .map(|v| ("name".to_string(), Value::from(v.as_str()))),
        )
        .chain(t.types.iter().map(|v| ("types".to_string(), json!(v))))
        .chain(
            t.text
                .iter()
                .map(|v| ("text".to_string(), Value::from(v.as_str()))),
        )
        .collect();
    Value::Object(fields)
}
