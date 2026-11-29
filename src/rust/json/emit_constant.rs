//! Rustdoc JSON conversion of emit_constant, emit_static, emit_type_alias.

use super::*;
use crate::model::{Kind, Symbol};
use serde_json::{Value, json};


impl Ctx<'_> {
    /// Builds the symbol of a `constant` item.
    pub(crate) fn emit_constant(
        &self,
        item: &Value,
        inner: &Value,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, cid.clone(), Kind::Constant, &name, parent);
        s.ty = Some(self.tref(&inner["type"]));
        let c = &inner["const"];
        s.value = c["value"]
            .as_str()
            .or_else(|| c["expr"].as_str())
            .map(String::from);
        if let Some(e) = c["expr"].as_str() {
            s.ext.insert("const_expr".into(), json!(e));
        }
        s
    }

    /// Builds the symbol of a `static` item.
    pub(crate) fn emit_static(
        &self,
        item: &Value,
        inner: &Value,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, cid.clone(), Kind::Variable, &name, parent);
        s.modifiers.push("static".into());
        if inner["is_unsafe"].as_bool() == Some(true) {
            s.modifiers.push("unsafe".into());
        }
        if inner["is_mutable"].as_bool() == Some(true) {
            s.modifiers.push("mut".into());
        }
        s.ty = Some(self.tref(&inner["type"]));
        s.value = inner["expr"].as_str().map(String::from);
        s
    }

    /// Builds the symbol of a `type_alias` item.
    pub(crate) fn emit_type_alias(
        &self,
        item: &Value,
        inner: &Value,
        cid: &String,
        name: &String,
        parent: Option<String>,
    ) -> Symbol {
        let mut s = self.base(item, cid.clone(), Kind::TypeAlias, &name, parent);
        self.apply_generics(&mut s, &inner["generics"]);
        s.ty = Some(self.tref(&inner["type"]));
        s
    }
}
