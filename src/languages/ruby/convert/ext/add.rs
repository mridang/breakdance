//! The list-merging writers of a symbol's extension map: a value added under a key that already
//! holds a different one turns the entry into a list.

use super::Ext;
use super::tags::tag_list;
use crate::languages::ruby::dump::{Tag, YParam};
use serde_json::{Value, json};

impl<'a> Ext<'a> {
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
