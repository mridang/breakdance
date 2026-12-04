//! The one place a symbol's extension map is written. The model keeps the YARD fields that have no
//! slot of their own in `Symbol.ext`; every value reaches the map through the methods of `Ext`.

use crate::base::html::Entry;
use crate::ruby::dump::{RbSig, Tag, YParam};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A symbol's extension map, written through typed methods.
pub(crate) struct Ext<'a>(&'a mut BTreeMap<String, Value>);

impl<'a> Ext<'a> {
    /// A writer over the map `map`.
    pub(crate) fn new(map: &'a mut BTreeMap<String, Value>) -> Self {
        Self(map)
    }

    /// Stores the text under `key`, replacing any value there.
    pub(crate) fn set_text(&mut self, key: &str, text: &str) {
        self.0.insert(key.into(), Value::from(text));
    }

    /// Stores the number under `key`, replacing any value there.
    pub(crate) fn set_number(&mut self, key: &str, number: u64) {
        self.0.insert(key.into(), Value::from(number));
    }

    /// Stores the list of texts under `key`, replacing any value there.
    pub(crate) fn set_texts(&mut self, key: &str, texts: &[&str]) {
        self.0.insert(key.into(), json!(texts));
    }

    /// Stores the tags under `tags`, unless there are none.
    pub(crate) fn set_tags(&mut self, tags: &[Tag]) {
        if !tags.is_empty() {
            self.0.insert("tags".into(), tag_list(tags));
        }
    }

    /// Stores the `@example` tags under `examples` as a list of name and text pairs, unless there
    /// are none.
    pub(crate) fn set_examples(&mut self, tags: &[Tag]) {
        let examples: Vec<Value> = tags
            .iter()
            .filter(|t| t.tag.as_deref() == Some("example"))
            .map(|t| json!({"name": t.name, "text": t.text}))
            .collect();
        if !examples.is_empty() {
            self.0.insert("examples".into(), Value::Array(examples));
        }
    }

    /// Stores the text under `key` unless the key already has a value.
    pub(crate) fn keep_text(&mut self, key: &str, text: &str) {
        self.0
            .entry(key.into())
            .or_insert_with(|| Value::from(text));
    }

    /// Stores the number under `key` unless the key already has a value.
    pub(crate) fn keep_number(&mut self, key: &str, number: u64) {
        self.0
            .entry(key.into())
            .or_insert_with(|| Value::from(number));
    }

    /// Adds the text under `key`; see [`Ext::add`].
    pub(crate) fn add_text(&mut self, key: &str, text: &str) {
        self.add(key, Value::from(text));
    }

    /// Adds `true` under `key`; see [`Ext::add`].
    pub(crate) fn add_flag(&mut self, key: &str) {
        self.add(key, Value::Bool(true));
    }

    /// Adds the number under `key`; see [`Ext::add`].
    pub(crate) fn add_number(&mut self, key: &str, number: u64) {
        self.add(key, Value::from(number));
    }

    /// Adds the parameters under `params`, each as its name and default; see [`Ext::add`].
    pub(crate) fn add_params(&mut self, params: &[YParam]) {
        if params.is_empty() {
            return;
        }
        let raw: Vec<Value> = params
            .iter()
            .map(|p| json!({"name": p.name, "default": p.default}))
            .collect();
        self.add("params", Value::Array(raw));
    }

    /// Adds the tags under `tags`; see [`Ext::add`].
    pub(crate) fn add_tags(&mut self, tags: &[Tag]) {
        if !tags.is_empty() {
            self.add("tags", tag_list(tags));
        }
    }

    /// Adds a value under `key`. The first value is stored as it is; a later value that differs
    /// from it makes the entry a list of the values seen, and a value already in the list is not
    /// added again.
    fn add(&mut self, key: &str, val: Value) {
        match self.0.get_mut(key) {
            None => {
                self.0.insert(key.into(), val);
            }
            Some(Value::Array(a)) if a.first().is_some_and(|f| f.is_array()) || !val.is_array() => {
                if !a.contains(&val) {
                    a.push(val);
                }
            }
            Some(cur) => {
                if *cur != val {
                    let old = cur.take();
                    *cur = json!([old, val]);
                }
            }
        }
    }
}

/// Stores the raw YARD method fields that have no model slot.
pub(crate) fn yard_method_ext(ext: &mut Ext<'_>, m: &Entry<RbSig>) {
    let s = &m.sig;
    ext.add_text("scope", s.scope.word());
    if let Some(v) = s.visibility {
        ext.add_text("visibility", v.word());
    }
    ext.add_text("path", &m.path);
    if let Some(v) = &s.file {
        ext.add_text("file", v);
    }
    if let Some(v) = s.line {
        ext.add_number("line", v);
    }
    if s.explicit {
        ext.add_flag("explicit");
    }
    if s.accessor {
        ext.add_flag("attr");
    }
    ext.add_params(&s.params);
    ext.add_tags(&s.tags);
}

/// The tags as the list of objects the map holds: each field is present only when it has a value.
fn tag_list(tags: &[Tag]) -> Value {
    Value::Array(
        tags.iter()
            .map(|t| {
                let mut o = serde_json::Map::new();
                if let Some(v) = &t.tag {
                    o.insert("tag".into(), Value::from(v.as_str()));
                }
                if let Some(v) = &t.name {
                    o.insert("name".into(), Value::from(v.as_str()));
                }
                if let Some(v) = &t.types {
                    o.insert("types".into(), json!(v));
                }
                if let Some(v) = &t.text {
                    o.insert("text".into(), Value::from(v.as_str()));
                }
                Value::Object(o)
            })
            .collect(),
    )
}
