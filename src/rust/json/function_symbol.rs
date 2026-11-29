//! Rustdoc JSON conversion of function_symbol.

use crate::model::{Kind, Signature, Symbol};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn function_symbol(
        &self,
        item: &Value,
        f: &Value,
        id: String,
        parent: Option<String>,
        in_trait: bool,
        impl_info: Option<&ImplInfo>,
    ) -> Symbol {
        let name = st(&item["name"]);
        let sig = &f["sig"];
        let inputs = sig["inputs"].as_array().cloned().unwrap_or_default();
        let has_self = inputs.first().is_some_and(|p| st(&p[0]) == "self");
        let kind = if has_self {
            Kind::Method
        } else {
            Kind::Function
        };
        let mut s = self.base(item, id, kind, name, parent);
        let h = &f["header"];
        for (flag, word) in [
            ("is_const", "const"),
            ("is_async", "async"),
            ("is_unsafe", "unsafe"),
        ] {
            if h[flag].as_bool() == Some(true) {
                s.modifiers.push(word.into());
            }
        }
        let abi = abi_name(&h["abi"]);
        if abi != "rust" {
            s.modifiers.push(format!("extern \"{abi}\""));
        }
        if in_trait && f["has_body"].as_bool() == Some(true) {
            s.modifiers.push("default".into());
        }
        self.apply_generics(&mut s, &f["generics"]);
        let params = self.build_params(&inputs, has_self, sig, &mut s);
        s.signature = Some(Signature {
            params,
            returns: (!sig["output"].is_null()).then(|| self.tref(&sig["output"])),
            throws: vec![],
        });
        if let Some(ii) = impl_info {
            s.ext.insert("impl_for".into(), json!(ii.for_text));
            if !ii.generics.is_empty() {
                s.ext.insert("impl_generics".into(), json!(ii.generics));
            }
            if !ii.wheres.is_empty() {
                s.ext.insert("impl_where".into(), json!(ii.wheres));
            }
        }
        s
    }
}
