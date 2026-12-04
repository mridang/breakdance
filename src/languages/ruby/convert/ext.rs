//! The one place a symbol's extension map is written. The model keeps the YARD fields that have no
//! slot of their own in `Symbol.ext`; every value reaches the map through the methods of `Ext`.
//! The list-merging methods live in `ext/add.rs`, the method fields in `ext/method.rs`, and the tag
//! encoding in `ext/tags.rs`.

mod add;
mod method;
mod tags;

pub(crate) use method::yard_method_ext;

use crate::languages::ruby::dump::Tag;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tags::tag_list;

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
}
