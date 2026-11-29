//! Rustdoc JSON conversion of emit_impls.

use crate::model::{Kind, Symbol, Visibility};
use serde_json::{Value, json};

use super::*;

impl Ctx<'_> {
    pub(crate) fn emit_impls(&self, out: &mut Out) {
        for item in self.index.values() {
            if item["crate_id"].as_u64() != Some(0) {
                continue;
            }
            let (k, imp) = item_kind(item);
            if k != "impl" {
                continue;
            }
            if imp["is_synthetic"].as_bool() == Some(true) || !imp["blanket_impl"].is_null() {
                continue;
            }
            let for_ty = &imp["for"];
            let for_text = self.render_type(for_ty);
            let local = tagged(for_ty)
                .filter(|(k, _)| *k == "resolved_path")
                .and_then(|(_, p)| p["id"].as_u64())
                .and_then(|id| self.canon.get(&id))
                .cloned();
            let has_trait = !imp["trait"].is_null();
            let trait_text = has_trait.then(|| self.render_path(&imp["trait"]));
            let generics_text = self.render_generics_decl(&imp["generics"]);
            let wheres = self.render_where(&imp["generics"]);
            let owner = match &local {
                Some(o) => o.clone(),
                None => {
                    let id = match &trait_text {
                        Some(t) => format!("impl {t} for {for_text}"),
                        None => format!("impl {for_text}"),
                    };
                    let mut s = Symbol::new(id.clone(), Kind::Extension, id.clone());
                    s.visibility = Visibility::Public;
                    self.apply_generics(&mut s, &imp["generics"]);
                    if imp["is_unsafe"].as_bool() == Some(true) {
                        s.modifiers.push("unsafe".into());
                    }
                    s.ext.insert("impl_for".into(), json!(for_text));
                    s.ext.insert("rust_kind".into(), json!("impl"));
                    self.keep_raw(item, &mut s);
                    out.syms.push(s);
                    id
                }
            };
            let info = ImplInfo {
                for_text: for_text.clone(),
                generics: generics_text.clone(),
                wheres: wheres.clone(),
            };
            let item_ids: Vec<u64> = imp["items"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_u64).collect())
                .unwrap_or_default();
            if let Some(tt) = trait_text {
                self.emit_trait_impl(out, item, imp, owner, item_ids, tt, generics_text, wheres);
            } else {
                for mid in item_ids {
                    if let Some(s) = self.assoc_symbol(mid, &owner, false, Some(&info)) {
                        out.syms.push(s);
                    }
                }
            }
        }
    }
}
