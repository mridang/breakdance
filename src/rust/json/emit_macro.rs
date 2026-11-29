//! Rustdoc JSON conversion of emit_macro, emit_proc_macro.

use super::*;
use crate::model::{Kind, Symbol};
use serde_json::{Value, json};


impl Ctx<'_> {
    /// Builds the symbol of a `macro` item.
    pub(crate) fn emit_macro(
        &self,
        item: &Value,
        inner: &Value,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, format!("{cid}!"), Kind::Macro, &name, parent);
        s.ext.insert("macro_text".into(), json!(st(inner)));
        s.ext.insert("rust_kind".into(), json!("macro_rules"));
        s
    }

    /// Builds the symbol of a `proc_macro` item.
    pub(crate) fn emit_proc_macro(
        &self,
        item: &Value,
        inner: &Value,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, format!("{cid}!"), Kind::Macro, &name, parent);
        s.ext.insert("rust_kind".into(), json!("proc_macro"));
        s.ext
            .insert("proc_macro_kind".into(), inner["kind"].clone());
        s.ext.insert("helpers".into(), inner["helpers"].clone());
        s
    }
}
